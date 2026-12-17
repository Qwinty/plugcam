#pragma once

#include <cstddef>
#include <cstdint>

namespace plugcam_mf {

// Tightly packed NV12: width*height Y bytes, then width*height/2 interleaved Cb,Cr bytes.
// Black is video-range Y=16, UV=128.
void FillBlackNv12(uint8_t* nv12, uint32_t width, uint32_t height) noexcept;

// BT.709 limited-range NV12 to X8R8G8B8 (B,G,R,255 in memory), tightly packed.
void ConvertNv12ToRgb32(const uint8_t* nv12, uint32_t width, uint32_t height,
                        uint8_t* rgb32) noexcept;

// An all-zero RGB32 frame, the black the stream emits when no valid producer frame exists.
void FillBlackRgb32(uint8_t* rgb32, uint32_t width, uint32_t height) noexcept;

}  // namespace plugcam_mf
