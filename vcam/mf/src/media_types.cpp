#include "media_types.h"

#include "attributes_forward.h"
#include "shm.h"

#include <mferror.h>
#include <ks.h>
#include <ksmedia.h>
#include <mfapi.h>
#include <mutex>

namespace plugcam_mf {
namespace {

HRESULT CloneMediaType(IMFMediaType& source, IMFMediaType** clone) {
    ComPtr<IMFMediaType> copy;
    PLUGCAM_RETURN_IF_FAILED(MFCreateMediaType(&copy));
    PLUGCAM_RETURN_IF_FAILED(source.CopyAllItems(copy.Get()));
    *clone = copy.Detach();
    return S_OK;
}

class MediaTypeHandler final : public IMFMediaTypeHandler {
public:
    explicit MediaTypeHandler(std::shared_ptr<const PlugcamMfHeader> config)
        : config_(std::move(config)) {}

    HRESULT Initialize() {
        const ModeList list = AdvertisedModes(ReadPreferredMode(config_.get()));
        ComPtr<IMFMediaType> first;
        PLUGCAM_RETURN_IF_FAILED(MakeMediaType(list.modes[0], &first));
        current_ = std::move(first);
        return S_OK;
    }

    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != __uuidof(IMFMediaTypeHandler)) return E_NOINTERFACE;
        *out = static_cast<IMFMediaTypeHandler*>(this);
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return lifetime_.AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override {
        const ULONG left = lifetime_.DropRef();
        if (!left) delete this;
        return left;
    }

    HRESULT STDMETHODCALLTYPE IsMediaTypeSupported(IMFMediaType* type,
                                                   IMFMediaType** closest) override {
        if (closest) *closest = nullptr;
        if (!type) return E_POINTER;
        MediaMode mode{};
        return ParseMediaType(*type, mode) ? S_OK : MF_E_INVALIDMEDIATYPE;
    }

    HRESULT STDMETHODCALLTYPE GetMediaTypeCount(DWORD* count) override {
        if (!count) return E_POINTER;
        *count = static_cast<DWORD>(AdvertisedModes(ReadPreferredMode(config_.get())).count);
        return S_OK;
    }

    HRESULT STDMETHODCALLTYPE GetMediaTypeByIndex(DWORD index, IMFMediaType** type) override {
        if (!type) return E_POINTER;
        *type = nullptr;
        const ModeList list = AdvertisedModes(ReadPreferredMode(config_.get()));
        if (index >= list.count) return MF_E_NO_MORE_TYPES;
        return MakeMediaType(list.modes[index], type);
    }

    HRESULT STDMETHODCALLTYPE SetCurrentMediaType(IMFMediaType* type) override {
        if (!type) return E_POINTER;
        MediaMode mode{};
        if (!ParseMediaType(*type, mode)) return MF_E_INVALIDMEDIATYPE;
        ComPtr<IMFMediaType> copy;
        PLUGCAM_RETURN_IF_FAILED(CloneMediaType(*type, &copy));
        std::scoped_lock lock(mutex_);
        current_ = std::move(copy);
        return S_OK;
    }

    HRESULT STDMETHODCALLTYPE GetCurrentMediaType(IMFMediaType** type) override {
        if (!type) return E_POINTER;
        *type = nullptr;
        std::scoped_lock lock(mutex_);
        return CloneMediaType(*current_.Get(), type);
    }

    HRESULT STDMETHODCALLTYPE GetMajorType(GUID* major) override {
        if (!major) return E_POINTER;
        *major = MFMediaType_Video;
        return S_OK;
    }

private:
    ComLifetime lifetime_;
    std::shared_ptr<const PlugcamMfHeader> config_;
    std::mutex mutex_;
    ComPtr<IMFMediaType> current_;
};

class StreamDescriptor final : public IMFStreamDescriptor {
public:
    HRESULT Initialize(std::shared_ptr<const PlugcamMfHeader> config) {
        const ModeList list = AdvertisedModes(ReadPreferredMode(config.get()));
        ComPtr<IMFMediaType> type;
        PLUGCAM_RETURN_IF_FAILED(MakeMediaType(list.modes[0], &type));
        IMFMediaType* types[] = {type.Get()};
        PLUGCAM_RETURN_IF_FAILED(MFCreateStreamDescriptor(kStreamId, 1, types, &base_));
        PLUGCAM_RETURN_IF_FAILED(base_->SetGUID(MF_DEVICESTREAM_STREAM_CATEGORY, PINNAME_VIDEO_CAPTURE));
        PLUGCAM_RETURN_IF_FAILED(base_->SetUINT32(MF_DEVICESTREAM_STREAM_ID, kStreamId));
        PLUGCAM_RETURN_IF_FAILED(base_->SetUINT32(MF_DEVICESTREAM_FRAMESERVER_SHARED, 1));
        PLUGCAM_RETURN_IF_FAILED(
            base_->SetUINT32(MF_DEVICESTREAM_ATTRIBUTE_FRAMESOURCE_TYPES, MFFrameSourceTypes_Color));
        PLUGCAM_RETURN_IF_FAILED(base_->SetString(MF_SD_STREAM_NAME, L"Plugcam Video"));

        auto* handler = new (std::nothrow) MediaTypeHandler(std::move(config));
        if (!handler) return E_OUTOFMEMORY;
        handler_.Attach(handler);
        return handler->Initialize();
    }

    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != __uuidof(IMFStreamDescriptor) &&
            iid != __uuidof(IMFAttributes)) {
            return E_NOINTERFACE;
        }
        *out = static_cast<IMFStreamDescriptor*>(this);
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return lifetime_.AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override {
        const ULONG left = lifetime_.DropRef();
        if (!left) delete this;
        return left;
    }

    HRESULT STDMETHODCALLTYPE GetStreamIdentifier(DWORD* id) override {
        return base_->GetStreamIdentifier(id);
    }
    HRESULT STDMETHODCALLTYPE GetMediaTypeHandler(IMFMediaTypeHandler** handler) override {
        if (!handler) return E_POINTER;
        return handler_.CopyTo(handler);
    }

    PLUGCAM_FORWARD_ATTRIBUTES(base_)

private:
    ComLifetime lifetime_;
    ComPtr<IMFStreamDescriptor> base_;
    ComPtr<IMFMediaTypeHandler> handler_;
};

}  // namespace

ModeList AdvertisedModes(const PreferredMode& preferred) noexcept {
    const auto& size = preferred.size;
    const auto& rate = preferred.rate;
    ModeList list{{}, 0};
    auto add = [&](bool nv12, uint32_t num, uint32_t den) {
        list.modes[list.count++] = MediaMode{nv12, size.width, size.height, num, den};
    };
    add(true, rate.num, rate.den);
    add(false, rate.num, rate.den);
    if (rate.num == 60 && rate.den == 1) {
        add(true, 30, 1);
        add(false, 30, 1);
    }
    return list;
}

HRESULT MakeMediaType(const MediaMode& mode, IMFMediaType** type) {
    ComPtr<IMFMediaType> result;
    PLUGCAM_RETURN_IF_FAILED(MFCreateMediaType(&result));
    PLUGCAM_RETURN_IF_FAILED(result->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video));
    PLUGCAM_RETURN_IF_FAILED(
        result->SetGUID(MF_MT_SUBTYPE, mode.nv12 ? MFVideoFormat_NV12 : MFVideoFormat_RGB32));
    PLUGCAM_RETURN_IF_FAILED(MFSetAttributeSize(result.Get(), MF_MT_FRAME_SIZE, mode.width, mode.height));
    PLUGCAM_RETURN_IF_FAILED(MFSetAttributeRatio(result.Get(), MF_MT_FRAME_RATE, mode.fps_num, mode.fps_den));
    PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_FIXED_SIZE_SAMPLES, TRUE));
    PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE));
    PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive));
    PLUGCAM_RETURN_IF_FAILED(MFSetAttributeRatio(result.Get(), MF_MT_PIXEL_ASPECT_RATIO, 1, 1));
    PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_DEFAULT_STRIDE, mode.Stride()));
    PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_SAMPLE_SIZE, static_cast<UINT32>(mode.SampleBytes())));
    // Teams and Windows Camera need explicit colorimetry on NV12 to render it unscaled.
    if (mode.nv12) {
        PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709));
        PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235));
        PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709));
        PLUGCAM_RETURN_IF_FAILED(result->SetUINT32(MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709));
    }
    *type = result.Detach();
    return S_OK;
}

bool ParseMediaType(IMFMediaType& type, MediaMode& mode) {
    GUID major{};
    GUID subtype{};
    UINT32 width = 0;
    UINT32 height = 0;
    UINT32 num = 0;
    UINT32 den = 0;
    if (FAILED(type.GetGUID(MF_MT_MAJOR_TYPE, &major)) || major != MFMediaType_Video ||
        FAILED(type.GetGUID(MF_MT_SUBTYPE, &subtype)) ||
        FAILED(MFGetAttributeSize(&type, MF_MT_FRAME_SIZE, &width, &height)) ||
        FAILED(MFGetAttributeRatio(&type, MF_MT_FRAME_RATE, &num, &den))) {
        return false;
    }
    const bool nv12 = subtype == MFVideoFormat_NV12;
    if ((!nv12 && subtype != MFVideoFormat_RGB32) || !IsAllowedSize(width, height) ||
        !IsAllowedRate(num, den)) {
        return false;
    }
    mode = MediaMode{nv12, width, height, num, den};
    return true;
}

HRESULT CreateStreamDescriptor(std::shared_ptr<const PlugcamMfHeader> config,
                               IMFStreamDescriptor** descriptor) {
    if (!descriptor) return E_POINTER;
    *descriptor = nullptr;
    ComPtr<StreamDescriptor> result;
    result.Attach(new (std::nothrow) StreamDescriptor);
    if (!result) return E_OUTOFMEMORY;
    PLUGCAM_RETURN_IF_FAILED(result->Initialize(std::move(config)));
    *descriptor = result.Detach();
    return S_OK;
}

}  // namespace plugcam_mf
