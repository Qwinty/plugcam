#include "activate.h"

namespace plugcam_mf {
namespace {

class ClassFactory final : public IClassFactory {
public:
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != IID_IClassFactory) return E_NOINTERFACE;
        *out = static_cast<IClassFactory*>(this);
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return lifetime_.AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override {
        const ULONG left = lifetime_.DropRef();
        if (!left) delete this;
        return left;
    }

    // The Frame Server creates an IMFActivate and sets the activation attributes on it.
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer, REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        ComPtr<IMFActivate> activate;
        PLUGCAM_RETURN_IF_FAILED(CreateActivate(&activate));
        return activate->QueryInterface(iid, out);
    }

    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) override {
        if (lock) ++module_references;
        else --module_references;
        return S_OK;
    }

private:
    ComLifetime lifetime_;
};

}  // namespace
}  // namespace plugcam_mf

STDAPI DllCanUnloadNow() {
    return plugcam_mf::module_references.load() == 0 ? S_OK : S_FALSE;
}

STDAPI DllGetClassObject(REFCLSID clsid, REFIID iid, LPVOID* out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (clsid != plugcam_mf::CLSID_PlugcamMfSource) return CLASS_E_CLASSNOTAVAILABLE;
    plugcam_mf::ComPtr<plugcam_mf::ClassFactory> factory;
    factory.Attach(new (std::nothrow) plugcam_mf::ClassFactory);
    return factory ? factory->QueryInterface(iid, out) : E_OUTOFMEMORY;
}
