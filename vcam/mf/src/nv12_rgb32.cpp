#include "nv12_rgb32.h"

#include <algorithm>
#include <cstring>

namespace plugcam_mf {
namespace {

uint8_t ClampColor(int scaled) noexcept {
    return static_cast<uint8_t>(std::clamp(scaled >> 8, 0, 255));
}

}  // namespace

void FillBlackNv12(uint8_t* nv12, uint32_t width, uint32_t height) noexcept {
    const size_t luma = static_cast<size_t>(width) * height;
    std::memset(nv12, 16, luma);
    std::memset(nv12 + luma, 128, luma / 2);
}

void FillBlackRgb32(uint8_t* rgb32, uint32_t width, uint32_t height) noexcept {
    std::memset(rgb32, 0, static_cast<size_t>(width) * height * 4);
}

void ConvertNv12ToRgb32(const uint8_t* nv12, uint32_t width, uint32_t height,
                        uint8_t* rgb32) noexcept {
    const uint8_t* luma = nv12;
    const uint8_t* chroma_plane = nv12 + static_cast<size_t>(width) * height;
    for (uint32_t y = 0; y < height; ++y) {
        const uint8_t* chroma = chroma_plane + static_cast<size_t>(y / 2) * width;
        for (uint32_t x = 0; x < width; x += 2) {
            const int cb = chroma[x] - 128;
            const int cr = chroma[x + 1] - 128;
            // BT.709 inverse coefficients scaled by 256, with rounding before the shift.
            const int blue = 541 * cb + 128;
            const int green = -55 * cb - 136 * cr + 128;
            const int red = 459 * cr + 128;
            for (uint32_t i = 0; i < 2; ++i) {
                const int y_scaled = 298 * (*luma++ - 16);
                *rgb32++ = ClampColor(y_scaled + blue);
                *rgb32++ = ClampColor(y_scaled + green);
                *rgb32++ = ClampColor(y_scaled + red);
                *rgb32++ = 255;
            }
        }
    }
}

}  // namespace plugcam_mf
