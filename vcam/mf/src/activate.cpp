#include "activate.h"

#include "attributes_forward.h"
#include "media_source.h"
#include "security.h"
#include "shm.h"

#include <string>

namespace plugcam_mf {
namespace {

HRESULT ReadString(IMFAttributes& attributes, REFGUID key, std::wstring& value) {
    wchar_t* raw = nullptr;
    UINT32 length = 0;
    PLUGCAM_RETURN_IF_FAILED(attributes.GetAllocatedString(key, &raw, &length));
    const std::unique_ptr<wchar_t, decltype(&CoTaskMemFree)> text(raw, CoTaskMemFree);
    value.assign(text.get(), length);
    return S_OK;
}

struct Activation {
    std::wstring map_name;
    std::wstring owner_sid;
    PreferredMode initial;
};

HRESULT ReadActivation(IMFAttributes& attributes, Activation& activation) {
    std::wstring nonce;
    UINT32 abi = 0;
    UINT64 packed_size = 0;
    UINT64 packed_rate = 0;
    if (FAILED(ReadString(attributes, MF_PLUGCAM_MAP_NAME, activation.map_name)) ||
        FAILED(ReadString(attributes, MF_PLUGCAM_OWNER_SID, activation.owner_sid)) ||
        FAILED(ReadString(attributes, MF_PLUGCAM_NONCE, nonce)) ||
        FAILED(attributes.GetUINT32(MF_PLUGCAM_ABI_VERSION, &abi)) ||
        FAILED(attributes.GetUINT64(MF_PLUGCAM_INITIAL_SIZE, &packed_size)) ||
        FAILED(attributes.GetUINT64(MF_PLUGCAM_INITIAL_RATE, &packed_rate))) {
        return E_INVALIDARG;
    }
    const auto width = static_cast<uint32_t>(packed_size >> 32);
    const auto height = static_cast<uint32_t>(packed_size);
    const auto num = static_cast<uint32_t>(packed_rate >> 32);
    const auto den = static_cast<uint32_t>(packed_rate);
    if (abi != kAbiVersion || !IsMapNameForNonce(activation.map_name, nonce) ||
        !IsValidOwnerSid(activation.owner_sid) || !IsAllowedSize(width, height) ||
        !IsAllowedRate(num, den)) {
        return E_INVALIDARG;
    }
    activation.initial = PreferredMode{{width, height}, {num, den}};
    return S_OK;
}

class Activate final : public IMFActivate {
public:
    explicit Activate(ComPtr<IMFAttributes> attributes) : attributes_(std::move(attributes)) {}

    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != __uuidof(IMFActivate) && iid != __uuidof(IMFAttributes)) {
            return E_NOINTERFACE;
        }
        *out = static_cast<IMFActivate*>(this);
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return lifetime_.AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override {
        const ULONG left = lifetime_.DropRef();
        if (!left) delete this;
        return left;
    }

    HRESULT STDMETHODCALLTYPE ActivateObject(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        // An unknown session is treated like Session 1: no mapping is the safe side.
        DWORD session_id = MAXDWORD;
        ProcessIdToSessionId(GetCurrentProcessId(), &session_id);
        try {
            ComPtr<IMFMediaSourceEx> source;
            PLUGCAM_RETURN_IF_FAILED(ActivateSource(*attributes_.Get(), session_id, &source));
            return source->QueryInterface(iid, out);
        } catch (const std::bad_alloc&) {
            return E_OUTOFMEMORY;
        }
    }
    HRESULT STDMETHODCALLTYPE ShutdownObject() override { return S_OK; }
    HRESULT STDMETHODCALLTYPE DetachObject() override { return S_OK; }

    PLUGCAM_FORWARD_ATTRIBUTES(attributes_)

private:
    ComLifetime lifetime_;
    ComPtr<IMFAttributes> attributes_;
};

}  // namespace

HRESULT ActivateSource(IMFAttributes& attributes, DWORD session_id, IMFMediaSourceEx** source) {
    Activation activation;
    PLUGCAM_RETURN_IF_FAILED(ReadActivation(attributes, activation));
    if (session_id != 0) return CreateMediaSource(nullptr, source);

    const std::wstring sddl = BuildMappingSddl(activation.owner_sid);
    std::shared_ptr<ShmMapping> mapping;
    PLUGCAM_RETURN_IF_FAILED(ShmMapping::Open(activation.map_name.c_str(), sddl, activation.initial, mapping));
    return CreateMediaSource(std::shared_ptr<PlugcamMfHeader>(mapping, mapping->header()), source);
}

HRESULT CreateActivate(IMFActivate** activate) {
    ComPtr<IMFAttributes> attributes;
    PLUGCAM_RETURN_IF_FAILED(MFCreateAttributes(&attributes, 8));
    ComPtr<Activate> result;
    result.Attach(new (std::nothrow) Activate(std::move(attributes)));
    if (!result) return E_OUTOFMEMORY;
    *activate = result.Detach();
    return S_OK;
}

}  // namespace plugcam_mf
