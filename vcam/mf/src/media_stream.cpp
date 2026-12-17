#include "media_stream.h"

#include "frame_pixels.h"
#include "sample_writer.h"
#include "shm.h"

#include <mferror.h>

#include <algorithm>
#include <chrono>
#include <condition_variable>
#include <new>
#include <system_error>
#include <utility>
#include <vector>

namespace plugcam_mf {
namespace {

int64_t QpcNow() noexcept {
    LARGE_INTEGER counter{};
    QueryPerformanceCounter(&counter);
    return counter.QuadPart;
}

HRESULT StampSample(IMFSample& sample, int64_t time, int64_t duration, bool discontinuity,
                    IUnknown* token) {
    PLUGCAM_RETURN_IF_FAILED(sample.SetSampleTime(time));
    PLUGCAM_RETURN_IF_FAILED(sample.SetSampleDuration(duration));
    if (discontinuity) {
        PLUGCAM_RETURN_IF_FAILED(sample.SetUINT32(MFSampleExtension_Discontinuity, TRUE));
    } else {
        PLUGCAM_RETURN_IF_FAILED(sample.DeleteItem(MFSampleExtension_Discontinuity));
    }
    if (token) {
        PLUGCAM_RETURN_IF_FAILED(sample.SetUnknown(MFSampleExtension_Token, token));
    } else {
        PLUGCAM_RETURN_IF_FAILED(sample.DeleteItem(MFSampleExtension_Token));
    }
    return S_OK;
}

}  // namespace

struct SampleFormat {
    MediaMode mode{};
    ComPtr<IMFMediaType> type;
    ComPtr<IMFDXGIDeviceManager> manager;
    uint64_t configuration = 1;
};

// State shared between the stream and its worker thread. The worker owns a reference, so it
// outlives a stream that is released from inside one of its own callbacks.
struct SamplePump {
    ComLifetime lifetime;
    std::mutex mutex;
    std::condition_variable changed;
    ComPtr<IMFMediaEventQueue> events;
    std::shared_ptr<PlugcamMfHeader> header;
    SampleFormat format;
    std::list<ComPtr<IUnknown>> requests;
    MF_STREAM_STATE state = MF_STREAM_STATE_STOPPED;
    uint64_t epoch = 0;
    bool closed = false;
    bool discontinuity = true;
    bool release_buffers = false;

    void Run() noexcept;
};

// Answers each RequestSample at the negotiated frame rate. The pacing is what Teams relies on:
// strictly increasing system-clock timestamps and an exact frame duration.
void SamplePump::Run() noexcept {
    const HRESULT com_hr = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    if (FAILED(com_hr)) {
        std::scoped_lock lock(mutex);
        if (!closed) events->QueueEventParamVar(MEError, GUID_NULL, com_hr, nullptr);
        return;
    }
    {
        SampleWriter writer;
        FramePixels pixels;
        LARGE_INTEGER frequency{};
        QueryPerformanceFrequency(&frequency);
        uint64_t observed_epoch = 0;
        int64_t deadline = 0;
        int64_t last_time = 0;

        std::unique_lock lock(mutex);
        while (!closed) {
            changed.wait(lock, [&] {
                return closed || release_buffers || (state == MF_STREAM_STATE_RUNNING && !requests.empty());
            });
            if (closed) break;
            if (release_buffers) {
                // Stopped: an idle camera keeps no frame buffers or GPU textures.
                release_buffers = false;
                pixels.Release();
                writer.Reset();
                continue;
            }

            const int64_t period = frequency.QuadPart * format.mode.fps_den / format.mode.fps_num;
            const int64_t now = QpcNow();
            if (observed_epoch != epoch || deadline == 0 || now - deadline > 2 * period) {
                observed_epoch = epoch;
                deadline = now;
            }
            if (now < deadline) {
                changed.wait_for(lock, std::chrono::duration<double>(
                    static_cast<double>(deadline - now) / static_cast<double>(frequency.QuadPart)));
                continue;
            }
            deadline += period;

            SampleFormat selected = format;
            auto token = requests.front();
            const bool first = discontinuity;
            lock.unlock();

            ComPtr<IMFSample> sample;
            HRESULT hr = S_OK;
            const int64_t time = std::max(MFGetSystemTime(), last_time + 1);
            try {
                const uint8_t* data = pixels.Read(header.get(), selected.mode);
                hr = writer.Write(selected.mode, selected.type.Get(), selected.manager.Get(),
                                  selected.configuration, data, &sample);
                if (SUCCEEDED(hr)) {
                    hr = StampSample(*sample.Get(), time, selected.mode.FrameDuration100ns(), first,
                                     token.Get());
                }
            } catch (const std::bad_alloc&) {
                hr = E_OUTOFMEMORY;
            }

            lock.lock();
            std::list<ComPtr<IUnknown>> completed;
            if (!closed && state == MF_STREAM_STATE_RUNNING && epoch == observed_epoch &&
                format.configuration == selected.configuration) {
                completed.splice(completed.end(), requests, requests.begin());
                if (SUCCEEDED(hr)) {
                    hr = events->QueueEventParamUnk(MEMediaSample, GUID_NULL, S_OK, sample.Get());
                    if (SUCCEEDED(hr)) {
                        last_time = time;
                        discontinuity = false;
                    }
                }
                if (FAILED(hr)) events->QueueEventParamVar(MEError, GUID_NULL, hr, nullptr);
            }
            lock.unlock();
            // The token and sample can hold caller-owned COM objects. Release them outside the mutex.
            completed.clear();
            sample.Reset();
            token.Reset();
            selected = {};
            lock.lock();
        }
    }
    header = {};
    format = {};
    CoUninitialize();
}

MediaStream::MediaStream(std::shared_ptr<SourceLink> link, std::shared_ptr<PlugcamMfHeader> header)
    : link_(std::move(link)), header_(std::move(header)) {}

MediaStream::~MediaStream() {
    Shutdown();
}

HRESULT MediaStream::Initialize() {
    PLUGCAM_RETURN_IF_FAILED(MFCreateEventQueue(&events_));
    PLUGCAM_RETURN_IF_FAILED(CreateStreamDescriptor(header_, &descriptor_));
    ComPtr<IMFMediaTypeHandler> handler;
    PLUGCAM_RETURN_IF_FAILED(descriptor_->GetMediaTypeHandler(&handler));
    ComPtr<IMFMediaType> type;
    PLUGCAM_RETURN_IF_FAILED(handler->GetCurrentMediaType(&type));

    pump_ = std::make_shared<SamplePump>();
    pump_->events = events_;
    pump_->header = header_;
    pump_->format.type = type;
    if (!ParseMediaType(*type.Get(), pump_->format.mode)) return MF_E_INVALIDMEDIATYPE;
    try {
        worker_ = std::thread([pump = pump_] { pump->Run(); });
    } catch (const std::system_error& error) {
        return HRESULT_FROM_WIN32(error.code().value());
    }
    return S_OK;
}

HRESULT MediaStream::QueryInterface(REFIID iid, void** out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (iid == IID_IUnknown || iid == __uuidof(IMFMediaStream2) || iid == __uuidof(IMFMediaStream) ||
        iid == __uuidof(IMFMediaEventGenerator)) {
        *out = static_cast<IMFMediaStream2*>(this);
    } else if (iid == __uuidof(IKsControl)) {
        *out = static_cast<IKsControl*>(this);
    } else {
        return E_NOINTERFACE;
    }
    AddRef();
    return S_OK;
}

HRESULT MediaStream::GetMediaSource(IMFMediaSource** source) {
    if (!source) return E_POINTER;
    *source = nullptr;
    std::scoped_lock lock(link_->mutex);
    if (!link_->source) return MF_E_SHUTDOWN;
    *source = link_->source;
    (*source)->AddRef();
    return S_OK;
}

HRESULT MediaStream::GetStreamDescriptor(IMFStreamDescriptor** descriptor) {
    if (!descriptor) return E_POINTER;
    *descriptor = nullptr;
    std::scoped_lock lock(pump_->mutex);
    return pump_->closed ? MF_E_SHUTDOWN : descriptor_.CopyTo(descriptor);
}

HRESULT MediaStream::RequestSample(IUnknown* token) {
    try {
        std::scoped_lock lock(pump_->mutex);
        if (pump_->closed) return MF_E_SHUTDOWN;
        if (pump_->state == MF_STREAM_STATE_STOPPED) return MF_E_INVALIDREQUEST;
        pump_->requests.emplace_back(token);
    } catch (const std::bad_alloc&) {
        return E_OUTOFMEMORY;
    }
    pump_->changed.notify_one();
    return S_OK;
}

HRESULT MediaStream::SetStreamState(MF_STREAM_STATE state) {
    std::list<ComPtr<IUnknown>> discarded;
    std::scoped_lock lock(pump_->mutex);
    if (pump_->closed) return MF_E_SHUTDOWN;
    if (state == pump_->state) return S_OK;
    switch (state) {
    case MF_STREAM_STATE_PAUSED:
        if (pump_->state != MF_STREAM_STATE_RUNNING) return MF_E_INVALID_STATE_TRANSITION;
        break;
    case MF_STREAM_STATE_STOPPED:
    case MF_STREAM_STATE_RUNNING:
        break;
    default:
        return MF_E_INVALID_STATE_TRANSITION;
    }
    pump_->state = state;
    ++pump_->epoch;
    if (state == MF_STREAM_STATE_STOPPED) {
        discarded.swap(pump_->requests);
        pump_->discontinuity = true;
        pump_->release_buffers = true;
    }
    pump_->changed.notify_one();
    return S_OK;
}

HRESULT MediaStream::GetStreamState(MF_STREAM_STATE* state) {
    if (!state) return E_POINTER;
    std::scoped_lock lock(pump_->mutex);
    if (pump_->closed) return MF_E_SHUTDOWN;
    *state = pump_->state;
    return S_OK;
}

HRESULT MediaStream::Start(IMFMediaType* type, const MediaMode& mode, const PROPVARIANT& position) {
    std::list<ComPtr<IUnknown>> discarded;
    std::scoped_lock lock(pump_->mutex);
    ComPtr<IMFMediaTypeHandler> handler;
    PLUGCAM_RETURN_IF_FAILED(descriptor_->GetMediaTypeHandler(&handler));
    PLUGCAM_RETURN_IF_FAILED(handler->SetCurrentMediaType(type));
    PLUGCAM_RETURN_IF_FAILED(events_->QueueEventParamVar(MEStreamStarted, GUID_NULL, S_OK, &position));
    pump_->format.type = type;
    pump_->format.mode = mode;
    ++pump_->format.configuration;
    pump_->discontinuity = true;
    pump_->state = MF_STREAM_STATE_RUNNING;
    ++pump_->epoch;
    pump_->changed.notify_one();

    if (header_) {
        sink_epoch_ = PublishStreamStart(header_.get(), SinkMode{mode.width, mode.height, mode.fps_num,
                                                                  mode.fps_den, mode.SinkSubtype()});
    }
    return S_OK;
}

HRESULT MediaStream::Stop() {
    std::list<ComPtr<IUnknown>> discarded;
    {
        std::scoped_lock lock(pump_->mutex);
        pump_->state = MF_STREAM_STATE_STOPPED;
        ++pump_->epoch;
        discarded.swap(pump_->requests);
        pump_->discontinuity = true;
        pump_->release_buffers = true;
        pump_->changed.notify_one();
        PublishStreamStop(header_.get(), std::exchange(sink_epoch_, 0));
    }
    return events_->QueueEventParamVar(MEStreamStopped, GUID_NULL, S_OK, nullptr);
}

void MediaStream::Shutdown() {
    if (pump_) {
        std::list<ComPtr<IUnknown>> discarded;
        {
            std::scoped_lock lock(pump_->mutex);
            if (pump_->closed) return;
            pump_->closed = true;
            pump_->state = MF_STREAM_STATE_STOPPED;
            ++pump_->epoch;
            discarded.swap(pump_->requests);
            pump_->changed.notify_one();
            PublishStreamStop(header_.get(), std::exchange(sink_epoch_, 0));
        }
        if (events_) events_->Shutdown();
        if (worker_.joinable()) {
            // A request token can release the last source reference on the worker itself.
            if (worker_.get_id() == std::this_thread::get_id()) worker_.detach();
            else worker_.join();
        }
    } else if (events_) {
        events_->Shutdown();
    }
}

void MediaStream::SetD3DManager(ComPtr<IMFDXGIDeviceManager> manager) {
    std::scoped_lock lock(pump_->mutex);
    pump_->format.manager = std::move(manager);
    ++pump_->format.configuration;
}

}  // namespace plugcam_mf
