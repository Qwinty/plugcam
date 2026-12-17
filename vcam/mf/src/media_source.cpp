#include "media_source.h"

#include "media_stream.h"
#include "media_types.h"

namespace plugcam_mf {
namespace {

// The sensor profile collection lives in mfsensorgroup.dll. Loading it on demand keeps the
// DLL's import table free of it; the Frame Server has it loaded already.
HRESULT AddLegacyProfile(IMFAttributes& attributes) {
    using CreateCollection = HRESULT(WINAPI*)(IMFSensorProfileCollection**);
    using CreateProfile = HRESULT(WINAPI*)(REFGUID, UINT32, LPCWSTR, IMFSensorProfile**);
    static const HMODULE module = LoadLibraryExW(L"mfsensorgroup.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!module) return HRESULT_FROM_WIN32(GetLastError());
    const auto create_collection =
        reinterpret_cast<CreateCollection>(GetProcAddress(module, "MFCreateSensorProfileCollection"));
    const auto create_profile =
        reinterpret_cast<CreateProfile>(GetProcAddress(module, "MFCreateSensorProfile"));
    if (!create_collection || !create_profile) return HRESULT_FROM_WIN32(ERROR_PROC_NOT_FOUND);

    ComPtr<IMFSensorProfileCollection> profiles;
    ComPtr<IMFSensorProfile> profile;
    PLUGCAM_RETURN_IF_FAILED(create_collection(&profiles));
    PLUGCAM_RETURN_IF_FAILED(create_profile(KSCAMERAPROFILE_Legacy, 0, nullptr, &profile));
    PLUGCAM_RETURN_IF_FAILED(profile->AddProfileFilter(kStreamId, L"((RES==;FRT<=60,1;SUT==))"));
    PLUGCAM_RETURN_IF_FAILED(profiles->AddProfile(profile.Get()));
    return attributes.SetUnknown(MF_DEVICEMFT_SENSORPROFILE_COLLECTION, profiles.Get());
}

class MediaSource final : public MediaEvents<IMFMediaSourceEx>, public IMFGetService {
public:
    explicit MediaSource(std::shared_ptr<SourceLink> link) : link_(std::move(link)) {
        link_->source = this;
    }
    ~MediaSource() { Shutdown(); }

    HRESULT Initialize(std::shared_ptr<PlugcamMfHeader> header);

    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override;
    ULONG STDMETHODCALLTYPE AddRef() override { return lifetime_.AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override;
    HRESULT STDMETHODCALLTYPE GetCharacteristics(DWORD* characteristics) override;
    HRESULT STDMETHODCALLTYPE CreatePresentationDescriptor(IMFPresentationDescriptor** descriptor) override;
    HRESULT STDMETHODCALLTYPE Start(IMFPresentationDescriptor* descriptor, const GUID* format,
                                    const PROPVARIANT* position) override;
    HRESULT STDMETHODCALLTYPE Stop() override;
    HRESULT STDMETHODCALLTYPE Pause() override;
    HRESULT STDMETHODCALLTYPE Shutdown() override;
    HRESULT STDMETHODCALLTYPE GetSourceAttributes(IMFAttributes** attributes) override;
    HRESULT STDMETHODCALLTYPE GetStreamAttributes(DWORD id, IMFAttributes** attributes) override;
    HRESULT STDMETHODCALLTYPE SetD3DManager(IUnknown* manager) override;
    HRESULT STDMETHODCALLTYPE GetService(REFGUID service, REFIID iid, LPVOID* out) override;

private:
    ComLifetime lifetime_;
    std::shared_ptr<SourceLink> link_;
    std::mutex mutex_;
    bool shutdown_ = false;
    bool started_ = false;
    ComPtr<IMFAttributes> attributes_;
    ComPtr<IMFPresentationDescriptor> presentation_;
    ComPtr<MediaStream> stream_;
};

HRESULT MediaSource::Initialize(std::shared_ptr<PlugcamMfHeader> header) {
    PLUGCAM_RETURN_IF_FAILED(MFCreateEventQueue(&events_));
    PLUGCAM_RETURN_IF_FAILED(MFCreateAttributes(&attributes_, 2));
    PLUGCAM_RETURN_IF_FAILED(attributes_->SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                                                  MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID));
    AddLegacyProfile(*attributes_.Get());  // Optional: the camera works without the profile.

    stream_.Attach(new (std::nothrow) MediaStream(link_, std::move(header)));
    if (!stream_) return E_OUTOFMEMORY;
    PLUGCAM_RETURN_IF_FAILED(stream_->Initialize());
    ComPtr<IMFStreamDescriptor> stream_descriptor;
    PLUGCAM_RETURN_IF_FAILED(stream_->GetStreamDescriptor(&stream_descriptor));
    IMFStreamDescriptor* descriptors[] = {stream_descriptor.Get()};
    PLUGCAM_RETURN_IF_FAILED(MFCreatePresentationDescriptor(1, descriptors, &presentation_));
    return presentation_->SelectStream(0);
}

HRESULT MediaSource::QueryInterface(REFIID iid, void** out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (iid == IID_IUnknown || iid == __uuidof(IMFMediaSourceEx) || iid == __uuidof(IMFMediaSource) ||
        iid == __uuidof(IMFMediaEventGenerator)) {
        *out = static_cast<IMFMediaSourceEx*>(this);
    } else if (iid == __uuidof(IMFGetService)) {
        *out = static_cast<IMFGetService*>(this);
    } else if (iid == __uuidof(IKsControl)) {
        *out = static_cast<IKsControl*>(this);
    } else {
        return E_NOINTERFACE;
    }
    AddRef();
    return S_OK;
}

ULONG MediaSource::Release() {
    ULONG left;
    {
        // Serialize the last Release with GetMediaSource's promotion of the weak parent pointer.
        std::scoped_lock lock(link_->mutex);
        left = lifetime_.DropRef();
        if (!left) link_->source = nullptr;
    }
    if (!left) delete this;
    return left;
}

HRESULT MediaSource::GetCharacteristics(DWORD* characteristics) {
    if (!characteristics) return E_POINTER;
    std::scoped_lock lock(mutex_);
    if (shutdown_) return MF_E_SHUTDOWN;
    *characteristics = MFMEDIASOURCE_IS_LIVE;
    return S_OK;
}

HRESULT MediaSource::CreatePresentationDescriptor(IMFPresentationDescriptor** descriptor) {
    if (!descriptor) return E_POINTER;
    *descriptor = nullptr;
    std::scoped_lock lock(mutex_);
    return shutdown_ ? MF_E_SHUTDOWN : presentation_->Clone(descriptor);
}

HRESULT MediaSource::Start(IMFPresentationDescriptor* descriptor, const GUID* format,
                           const PROPVARIANT* position) {
    if (!descriptor || !position) return E_INVALIDARG;
    if (format && *format != GUID_NULL) return MF_E_UNSUPPORTED_TIME_FORMAT;
    // Frame Server passes VT_EMPTY; some clients pass a VT_I8 start time.
    if (position->vt != VT_EMPTY && position->vt != VT_I8) return MF_E_INVALIDREQUEST;

    std::scoped_lock lock(mutex_);
    if (shutdown_) return MF_E_SHUTDOWN;
    DWORD count = 0;
    PLUGCAM_RETURN_IF_FAILED(descriptor->GetStreamDescriptorCount(&count));
    if (count != 1) return MF_E_INVALIDREQUEST;
    BOOL selected = FALSE;
    ComPtr<IMFStreamDescriptor> stream_descriptor;
    PLUGCAM_RETURN_IF_FAILED(descriptor->GetStreamDescriptorByIndex(0, &selected, &stream_descriptor));
    DWORD id = 0;
    PLUGCAM_RETURN_IF_FAILED(stream_descriptor->GetStreamIdentifier(&id));
    if (!selected || id != kStreamId) return MF_E_INVALIDREQUEST;

    ComPtr<IMFMediaTypeHandler> handler;
    ComPtr<IMFMediaType> type;
    PLUGCAM_RETURN_IF_FAILED(stream_descriptor->GetMediaTypeHandler(&handler));
    PLUGCAM_RETURN_IF_FAILED(handler->GetCurrentMediaType(&type));
    MediaMode mode{};
    if (!ParseMediaType(*type.Get(), mode)) return MF_E_INVALIDMEDIATYPE;

    PROPVARIANT start_time{};
    start_time.vt = VT_I8;
    start_time.hVal.QuadPart = MFGetSystemTime();
    PLUGCAM_RETURN_IF_FAILED(stream_->Start(type.Get(), mode, start_time));
    PLUGCAM_RETURN_IF_FAILED(events_->QueueEventParamUnk(started_ ? MEUpdatedStream : MENewStream, GUID_NULL,
                                                         S_OK, static_cast<IMFMediaStream2*>(stream_.Get())));
    started_ = true;
    return events_->QueueEventParamVar(MESourceStarted, GUID_NULL, S_OK, &start_time);
}

HRESULT MediaSource::Stop() {
    std::scoped_lock lock(mutex_);
    if (shutdown_) return MF_E_SHUTDOWN;
    PLUGCAM_RETURN_IF_FAILED(stream_->Stop());
    return events_->QueueEventParamVar(MESourceStopped, GUID_NULL, S_OK, nullptr);
}

HRESULT MediaSource::Pause() {
    std::scoped_lock lock(mutex_);
    return shutdown_ ? MF_E_SHUTDOWN : MF_E_INVALID_STATE_TRANSITION;
}

HRESULT MediaSource::Shutdown() {
    ComPtr<MediaStream> stream;
    {
        std::scoped_lock lock(mutex_, link_->mutex);
        if (shutdown_) return S_OK;
        shutdown_ = true;
        link_->source = nullptr;
        stream = std::move(stream_);
        attributes_.Reset();
        presentation_.Reset();
    }
    if (stream) stream->Shutdown();
    if (events_) events_->Shutdown();
    return S_OK;
}

HRESULT MediaSource::GetSourceAttributes(IMFAttributes** attributes) {
    if (!attributes) return E_POINTER;
    *attributes = nullptr;
    std::scoped_lock lock(mutex_);
    return shutdown_ ? MF_E_SHUTDOWN : attributes_.CopyTo(attributes);
}

HRESULT MediaSource::GetStreamAttributes(DWORD id, IMFAttributes** attributes) {
    if (!attributes) return E_POINTER;
    *attributes = nullptr;
    std::scoped_lock lock(mutex_);
    if (shutdown_) return MF_E_SHUTDOWN;
    if (id != kStreamId) return MF_E_INVALIDSTREAMNUMBER;
    ComPtr<IMFStreamDescriptor> descriptor;
    PLUGCAM_RETURN_IF_FAILED(stream_->GetStreamDescriptor(&descriptor));
    return descriptor.CopyTo(attributes);
}

HRESULT MediaSource::SetD3DManager(IUnknown* manager) {
    std::scoped_lock lock(mutex_);
    if (shutdown_) return MF_E_SHUTDOWN;
    ComPtr<IMFDXGIDeviceManager> dxgi;
    const HRESULT hr = manager ? manager->QueryInterface(IID_PPV_ARGS(&dxgi)) : S_OK;
    stream_->SetD3DManager(std::move(dxgi));
    return hr;
}

HRESULT MediaSource::GetService(REFGUID service, REFIID iid, LPVOID* out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    std::scoped_lock lock(mutex_);
    if (shutdown_) return MF_E_SHUTDOWN;
    if (service != MF_MEDIASOURCE_SERVICE && service != MF_WRAPPED_OBJECT) {
        return MF_E_UNSUPPORTED_SERVICE;
    }
    return QueryInterface(iid, out);
}

}  // namespace

HRESULT CreateMediaSource(std::shared_ptr<PlugcamMfHeader> header, IMFMediaSourceEx** source) noexcept {
    if (!source) return E_POINTER;
    *source = nullptr;
    try {
        ComPtr<MediaSource> instance;
        instance.Attach(new MediaSource(std::make_shared<SourceLink>()));
        PLUGCAM_RETURN_IF_FAILED(instance->Initialize(std::move(header)));
        *source = static_cast<IMFMediaSourceEx*>(instance.Detach());
        return S_OK;
    } catch (const std::bad_alloc&) {
        return E_OUTOFMEMORY;
    }
}

}  // namespace plugcam_mf
