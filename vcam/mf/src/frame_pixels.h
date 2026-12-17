#pragma once

#include "media_types.h"
#include "nv12_rgb32.h"
#include "shm.h"

#include <vector>

namespace plugcam_mf {

// Produces the pixels of one sample in the negotiated format. The source never scales: a frame
// that does not match the negotiated size exactly, or any untrusted header, yields black.
// Used by one stream worker thread.
class FramePixels {
public:
    const uint8_t* Read(const PlugcamMfHeader* header, const MediaMode& mode) {
        return Read(mode, [&](uint8_t* nv12) { return ReadFrame(header, mode.width, mode.height, nv12); });
    }

    // `read_frame(uint8_t* nv12)` fills the scratch buffer and returns true only for a stable,
    // validated frame. It may write the buffer even when it returns false (a torn read), so the
    // scratch is never returned or reused as black.
    template <class ReadFrameFn>
    const uint8_t* Read(const MediaMode& mode, ReadFrameFn&& read_frame) {
        nv12_.resize(static_cast<size_t>(Nv12Bytes(mode.width, mode.height)));
        if (!read_frame(nv12_.data())) return Black(mode);
        if (mode.nv12) return nv12_.data();
        rgb_.resize(mode.SampleBytes());
        ConvertNv12ToRgb32(nv12_.data(), mode.width, mode.height, rgb_.data());
        return rgb_.data();
    }

    // An idle stream keeps no frame buffers.
    void Release() {
        std::vector<uint8_t>().swap(nv12_);
        std::vector<uint8_t>().swap(rgb_);
        std::vector<uint8_t>().swap(black_);
        black_mode_ = {};
    }

private:
    // Black lives in its own buffer so live reads, torn or not, can never dirty it. It is filled
    // once per mode and stays valid across live frames.
    const uint8_t* Black(const MediaMode& mode) {
        const bool cached = !black_.empty() && black_mode_.nv12 == mode.nv12 &&
                            black_mode_.width == mode.width && black_mode_.height == mode.height;
        if (!cached) {
            black_.resize(mode.SampleBytes());
            if (mode.nv12) FillBlackNv12(black_.data(), mode.width, mode.height);
            else FillBlackRgb32(black_.data(), mode.width, mode.height);
            black_mode_ = mode;
        }
        return black_.data();
    }

    std::vector<uint8_t> nv12_;
    std::vector<uint8_t> rgb_;
    std::vector<uint8_t> black_;
    MediaMode black_mode_{};
};

}  // namespace plugcam_mf
