#pragma once

#include "internal.h"

#include <array>

namespace plugcam_mf {

struct MediaMode {
    bool nv12;
    uint32_t width;
    uint32_t height;
    uint32_t fps_num;
    uint32_t fps_den;

    uint32_t SinkSubtype() const noexcept { return nv12 ? kSubtypeNv12 : kSubtypeRgb32; }
    uint32_t Stride() const noexcept { return nv12 ? width : width * 4; }
    size_t SampleBytes() const noexcept {
        return nv12 ? static_cast<size_t>(Nv12Bytes(width, height))
                    : static_cast<size_t>(width) * height * 4;
    }
    int64_t FrameDuration100ns() const noexcept {
        return 10'000'000LL * fps_den / fps_num;
    }
};

struct ModeList {
    std::array<MediaMode, 4> modes;
    size_t count;
};

// NV12 first (Teams negotiates it), then RGB32; a 60 fps preference also offers both at 30.
ModeList AdvertisedModes(const PreferredMode& preferred) noexcept;

HRESULT MakeMediaType(const MediaMode& mode, IMFMediaType** type);

// Accepts any allowlisted size and rate in NV12 or RGB32, not only what is advertised right now:
// a client may hold a type from before the app changed its preferred mode, and the producer
// adapts to whatever the stream negotiates.
bool ParseMediaType(IMFMediaType& type, MediaMode& mode);

// A stream descriptor whose media type handler reads the producer's preferred mode from the
// shared header on every call. `config` may be null, which advertises the fallback mode.
HRESULT CreateStreamDescriptor(std::shared_ptr<const PlugcamMfHeader> config,
                               IMFStreamDescriptor** descriptor);

}  // namespace plugcam_mf
