#include "shm.h"

#include <cstring>

namespace plugcam_mf {
namespace {

constexpr int kMaxRetries = 8;

LONG64 ReadSeq(const volatile LONG64& seq) noexcept {
    return seq;
}

LONG ReadSeq(const volatile LONG& seq) noexcept {
    return seq;
}

}  // namespace

PreferredMode ReadPreferredMode(const PlugcamMfHeader* header) noexcept {
    if (!header) return kFallbackMode;
    for (int attempt = 0; attempt < kMaxRetries; ++attempt) {
        const LONG before = ReadSeq(header->config_seq);
        if ((before & 1) != 0) continue;
        MemoryBarrier();
        const uint32_t width = header->preferred_width;
        const uint32_t height = header->preferred_height;
        const uint32_t num = header->preferred_fps_num;
        const uint32_t den = header->preferred_fps_den;
        MemoryBarrier();
        if (ReadSeq(header->config_seq) == before) return SanitizeMode(width, height, num, den);
    }
    return kFallbackMode;
}

bool ReadFrame(const PlugcamMfHeader* header, uint32_t width, uint32_t height,
               uint8_t* nv12) noexcept {
    if (!header) return false;
    const uint64_t bytes = Nv12Bytes(width, height);
    if (width == 0 || height == 0 || bytes > kSlotCapacity) return false;

    for (int attempt = 0; attempt < kMaxRetries; ++attempt) {
        const LONG64 before = ReadSeq(header->seq);
        if ((before & 1) != 0) continue;
        MemoryBarrier();

        const LONG slot = header->active_slot;
        const bool valid = (header->frame_flags & kFrameBlack) == 0 && (slot == 0 || slot == 1) &&
                           header->frame_width == width && header->frame_height == height &&
                           header->y_stride == width && header->uv_stride == width &&
                           header->valid_bytes == bytes;
        if (valid) {
            // The slot offsets are fixed by the ABI. The header's copies are never trusted here.
            const auto* base = reinterpret_cast<const uint8_t*>(header);
            std::memcpy(nv12, base + (slot == 0 ? kSlot0Offset : kSlot1Offset),
                        static_cast<size_t>(bytes));
        }
        MemoryBarrier();
        if (ReadSeq(header->seq) == before) return valid;
    }
    return false;
}

}  // namespace plugcam_mf
