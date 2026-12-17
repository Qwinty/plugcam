#pragma once

#include "media_types.h"

#include <ks.h>
#include <ksmedia.h>
#include <devicetopology.h>

#include <list>
#include <mutex>
#include <thread>

namespace plugcam_mf {

// IMFMediaEventGenerator and IKsControl shared by the source and its stream. The Frame Server
// probes IKsControl; every property set is reported as not found.
template <class Interface>
class MediaEvents : public Interface, public IKsControl {
public:
    HRESULT STDMETHODCALLTYPE GetEvent(DWORD flags, IMFMediaEvent** event) override {
        return events_->GetEvent(flags, event);
    }
    HRESULT STDMETHODCALLTYPE BeginGetEvent(IMFAsyncCallback* callback, IUnknown* state) override {
        return events_->BeginGetEvent(callback, state);
    }
    HRESULT STDMETHODCALLTYPE EndGetEvent(IMFAsyncResult* result, IMFMediaEvent** event) override {
        return events_->EndGetEvent(result, event);
    }
    HRESULT STDMETHODCALLTYPE QueueEvent(MediaEventType type, REFGUID extended_type, HRESULT status,
                                         const PROPVARIANT* value) override {
        return events_->QueueEventParamVar(type, extended_type, status, value);
    }
    HRESULT STDMETHODCALLTYPE KsProperty(PKSPROPERTY, ULONG, void*, ULONG, ULONG* returned) override {
        return Unsupported(returned);
    }
    HRESULT STDMETHODCALLTYPE KsMethod(PKSMETHOD, ULONG, void*, ULONG, ULONG* returned) override {
        return Unsupported(returned);
    }
    HRESULT STDMETHODCALLTYPE KsEvent(PKSEVENT, ULONG, void*, ULONG, ULONG* returned) override {
        return Unsupported(returned);
    }

protected:
    ComPtr<IMFMediaEventQueue> events_;

private:
    static HRESULT Unsupported(ULONG* returned) {
        if (returned) *returned = 0;
        return HRESULT_FROM_WIN32(ERROR_SET_NOT_FOUND);
    }
};

// Lets a stream reach its parent source without keeping it alive.
struct SourceLink {
    std::mutex mutex;
    IMFMediaSource* source = nullptr;
};

struct SamplePump;

class MediaStream final : public MediaEvents<IMFMediaStream2> {
public:
    // `header` is the mapped IPC section, or null when the source defers IPC (Session-1 probe).
    MediaStream(std::shared_ptr<SourceLink> link, std::shared_ptr<PlugcamMfHeader> header);
    ~MediaStream();

    HRESULT Initialize();
    HRESULT Start(IMFMediaType* type, const MediaMode& mode, const PROPVARIANT& position);
    HRESULT Stop();
    void Shutdown();
    void SetD3DManager(ComPtr<IMFDXGIDeviceManager> manager);

    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override;
    ULONG STDMETHODCALLTYPE AddRef() override { return lifetime_.AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override {
        const ULONG left = lifetime_.DropRef();
        if (!left) delete this;
        return left;
    }
    HRESULT STDMETHODCALLTYPE GetMediaSource(IMFMediaSource** source) override;
    HRESULT STDMETHODCALLTYPE GetStreamDescriptor(IMFStreamDescriptor** descriptor) override;
    HRESULT STDMETHODCALLTYPE RequestSample(IUnknown* token) override;
    HRESULT STDMETHODCALLTYPE SetStreamState(MF_STREAM_STATE state) override;
    HRESULT STDMETHODCALLTYPE GetStreamState(MF_STREAM_STATE* state) override;

private:
    ComLifetime lifetime_;
    std::shared_ptr<SourceLink> link_;
    std::shared_ptr<PlugcamMfHeader> header_;
    ComPtr<IMFStreamDescriptor> descriptor_;
    std::shared_ptr<SamplePump> pump_;
    std::thread worker_;
    uint32_t sink_epoch_ = 0;
};

}  // namespace plugcam_mf
