// Plugcam Media Foundation virtual camera: the contract between the COM source (plugcam_mf.dll,
// loaded by the Windows Frame Server in Session 0) and the Plugcam app that feeds it frames.
// Apache-2.0 licensed, clean-room.
#pragma once

#include <windows.h>

#include <bit>
#include <cstddef>
#include <cstdint>
#include <string_view>
#include <type_traits>

namespace plugcam_mf {

inline constexpr GUID CLSID_PlugcamMfSource{
    0x95018EAA, 0xABD3, 0x4664, {0xB4, 0x73, 0xF1, 0x18, 0x57, 0xC8, 0x14, 0xB6}};

// Activation attributes the app sets on the virtual camera. Strings are LPWSTR.
inline constexpr GUID MF_PLUGCAM_MAP_NAME{  // Global\PlugcamMf_<sha256(nonce)>
    0x3E9D6310, 0x17A2, 0x43E1, {0x8B, 0xB7, 0xFC, 0x83, 0xC4, 0x47, 0x5F, 0x91}};
inline constexpr GUID MF_PLUGCAM_OWNER_SID{  // canonical user SID string
    0xE41B7DB8, 0xEF74, 0x47A0, {0xB4, 0xE2, 0x66, 0xA9, 0xCC, 0xCD, 0xCA, 0x16}};
inline constexpr GUID MF_PLUGCAM_NONCE{  // 32 lowercase hex characters
    0x4251A58D, 0x1414, 0x4CB4, {0xA0, 0xFF, 0x3F, 0xF0, 0x2C, 0xAB, 0x51, 0xAA}};
inline constexpr GUID MF_PLUGCAM_ABI_VERSION{  // UINT32, kAbiVersion
    0xC3A2913E, 0x4416, 0x4101, {0xBC, 0x99, 0x39, 0x08, 0xEF, 0x47, 0xCD, 0xAC}};
inline constexpr GUID MF_PLUGCAM_INITIAL_SIZE{  // UINT64, (width << 32) | height
    0x07CD6B90, 0xE9A0, 0x41C2, {0x90, 0x5F, 0x56, 0x60, 0x42, 0x87, 0x84, 0xC7}};
inline constexpr GUID MF_PLUGCAM_INITIAL_RATE{  // UINT64, (fps_num << 32) | fps_den
    0x897E055C, 0x5B65, 0x4A78, {0xB7, 0xAC, 0x77, 0xCA, 0xEA, 0x5C, 0x60, 0xFE}};

inline constexpr wchar_t kClsidString[] = L"{95018EAA-ABD3-4664-B473-F11857C814B6}";
inline constexpr wchar_t kFriendlyName[] = L"Plugcam Media Foundation Camera";
inline constexpr std::wstring_view kMappingPrefix = L"Global\\PlugcamMf_";
inline constexpr size_t kNonceLength = 32;

inline constexpr char kMagic[4] = {'P', 'C', 'M', 'F'};
inline constexpr uint16_t kAbiVersion = 1;
inline constexpr uint16_t kHeaderBytes = 256;
inline constexpr uint32_t kFormatNv12 = 1;
inline constexpr uint32_t kMaxWidth = 3840;
inline constexpr uint32_t kMaxHeight = 3840;  // Portrait 4K is 2160x3840.

// One NV12 slot holds 3840x2160x3/2 = 12441600 bytes, rounded up to whole pages.
inline constexpr uint32_t kSlotCapacity = 12443648;
inline constexpr uint32_t kSlot0Offset = 4096;
inline constexpr uint32_t kSlot1Offset = kSlot0Offset + kSlotCapacity;
inline constexpr uint32_t kMappingSize = kSlot0Offset + 2 * kSlotCapacity;

inline constexpr uint32_t kFrameBlack = 1u << 0;
inline constexpr uint32_t kFrameProducerLive = 1u << 1;

inline constexpr uint32_t kSubtypeNone = 0;
inline constexpr uint32_t kSubtypeNv12 = 1;
inline constexpr uint32_t kSubtypeRgb32 = 2;

// The producer owns the frame and config blocks. Only the COM source writes the sink block.
// Every block is a seqlock: an even sequence is stable, an odd one means a write is in progress.
struct alignas(8) PlugcamMfHeader {
    char magic[4];                  // 0
    uint16_t abi_version;           // 4
    uint16_t header_bytes;          // 6
    uint32_t mapping_size;          // 8
    uint32_t slot_capacity;         // 12
    uint32_t max_width;             // 16
    uint32_t max_height;            // 20
    uint32_t format_code;           // 24
    uint32_t reserved0;             // 28

    volatile LONG64 seq;            // 32
    volatile LONG active_slot;      // 40
    uint32_t frame_flags;           // 44
    uint64_t frame_counter;         // 48
    int64_t producer_qpc;           // 56
    uint32_t frame_width;           // 64
    uint32_t frame_height;          // 68
    uint32_t y_stride;              // 72
    uint32_t uv_stride;             // 76
    uint32_t valid_bytes;           // 80
    uint32_t producer_pid;          // 84
    uint64_t slot0_offset;          // 88
    uint64_t slot1_offset;          // 96

    volatile LONG config_seq;       // 104
    uint32_t preferred_width;       // 108
    uint32_t preferred_height;      // 112
    uint32_t preferred_fps_num;     // 116
    uint32_t preferred_fps_den;     // 120
    uint32_t reserved1;             // 124

    volatile LONG sink_seq;         // 128
    uint32_t streaming;             // 132
    uint32_t active_width;          // 136
    uint32_t active_height;         // 140
    uint32_t active_fps_num;        // 144
    uint32_t active_fps_den;        // 148
    uint32_t active_subtype;        // 152
    uint32_t stream_epoch;          // 156
    uint8_t reserved2[96];          // 160
};

static_assert(std::endian::native == std::endian::little);
static_assert(std::is_standard_layout_v<PlugcamMfHeader>);
static_assert(sizeof(LONG) == 4 && sizeof(LONG64) == 8);
static_assert(sizeof(PlugcamMfHeader) == 256);
static_assert(alignof(PlugcamMfHeader) == 8);
static_assert(offsetof(PlugcamMfHeader, magic) == 0);
static_assert(offsetof(PlugcamMfHeader, abi_version) == 4);
static_assert(offsetof(PlugcamMfHeader, header_bytes) == 6);
static_assert(offsetof(PlugcamMfHeader, mapping_size) == 8);
static_assert(offsetof(PlugcamMfHeader, slot_capacity) == 12);
static_assert(offsetof(PlugcamMfHeader, max_width) == 16);
static_assert(offsetof(PlugcamMfHeader, max_height) == 20);
static_assert(offsetof(PlugcamMfHeader, format_code) == 24);
static_assert(offsetof(PlugcamMfHeader, reserved0) == 28);
static_assert(offsetof(PlugcamMfHeader, seq) == 32);
static_assert(offsetof(PlugcamMfHeader, active_slot) == 40);
static_assert(offsetof(PlugcamMfHeader, frame_flags) == 44);
static_assert(offsetof(PlugcamMfHeader, frame_counter) == 48);
static_assert(offsetof(PlugcamMfHeader, producer_qpc) == 56);
static_assert(offsetof(PlugcamMfHeader, frame_width) == 64);
static_assert(offsetof(PlugcamMfHeader, frame_height) == 68);
static_assert(offsetof(PlugcamMfHeader, y_stride) == 72);
static_assert(offsetof(PlugcamMfHeader, uv_stride) == 76);
static_assert(offsetof(PlugcamMfHeader, valid_bytes) == 80);
static_assert(offsetof(PlugcamMfHeader, producer_pid) == 84);
static_assert(offsetof(PlugcamMfHeader, slot0_offset) == 88);
static_assert(offsetof(PlugcamMfHeader, slot1_offset) == 96);
static_assert(offsetof(PlugcamMfHeader, config_seq) == 104);
static_assert(offsetof(PlugcamMfHeader, preferred_width) == 108);
static_assert(offsetof(PlugcamMfHeader, preferred_height) == 112);
static_assert(offsetof(PlugcamMfHeader, preferred_fps_num) == 116);
static_assert(offsetof(PlugcamMfHeader, preferred_fps_den) == 120);
static_assert(offsetof(PlugcamMfHeader, reserved1) == 124);
static_assert(offsetof(PlugcamMfHeader, sink_seq) == 128);
static_assert(offsetof(PlugcamMfHeader, streaming) == 132);
static_assert(offsetof(PlugcamMfHeader, active_width) == 136);
static_assert(offsetof(PlugcamMfHeader, active_height) == 140);
static_assert(offsetof(PlugcamMfHeader, active_fps_num) == 144);
static_assert(offsetof(PlugcamMfHeader, active_fps_den) == 148);
static_assert(offsetof(PlugcamMfHeader, active_subtype) == 152);
static_assert(offsetof(PlugcamMfHeader, stream_epoch) == 156);
static_assert(offsetof(PlugcamMfHeader, reserved2) == 160);
static_assert(kSlotCapacity == ((3840u * 2160u * 3u / 2u + 4095u) & ~4095u));
static_assert(kSlot1Offset == 12447744);
static_assert(kMappingSize == 24891392);

struct FrameSize {
    uint32_t width;
    uint32_t height;
};

struct FrameRate {
    uint32_t num;
    uint32_t den;
};

// Mirrors OutputAspect::vcam_size in src-tauri/src/settings.rs.
inline constexpr FrameSize kAllowedSizes[16] = {
    {1280, 720},  {1920, 1080}, {2560, 1440}, {3840, 2160},  // 16:9
    {960, 720},   {1440, 1080}, {1920, 1440}, {2880, 2160},  // 4:3
    {720, 720},   {1080, 1080}, {1440, 1440}, {2160, 2160},  // 1:1
    {720, 1280},  {1080, 1920}, {1440, 2560}, {2160, 3840},  // 9:16
};
inline constexpr FrameRate kAllowedRates[2] = {{30, 1}, {60, 1}};

struct PreferredMode {
    FrameSize size;
    FrameRate rate;
};
inline constexpr PreferredMode kFallbackMode{{1280, 720}, {30, 1}};

constexpr uint64_t Nv12Bytes(uint32_t width, uint32_t height) noexcept {
    return static_cast<uint64_t>(width) * height * 3 / 2;
}

constexpr bool IsAllowedSize(uint32_t width, uint32_t height) noexcept {
    for (const auto& size : kAllowedSizes) {
        if (size.width == width && size.height == height) return true;
    }
    return false;
}

constexpr bool IsAllowedRate(uint32_t num, uint32_t den) noexcept {
    for (const auto& rate : kAllowedRates) {
        if (rate.num == num && rate.den == den) return true;
    }
    return false;
}

// Anything outside the allowlist, from an untrusted header or an activation attribute, falls back.
constexpr PreferredMode SanitizeMode(uint32_t width, uint32_t height, uint32_t num,
                                     uint32_t den) noexcept {
    return IsAllowedSize(width, height) && IsAllowedRate(num, den)
               ? PreferredMode{{width, height}, {num, den}}
               : kFallbackMode;
}

constexpr uint64_t PackPair(uint32_t high, uint32_t low) noexcept {
    return (static_cast<uint64_t>(high) << 32) | low;
}

constexpr bool IsLowerHexNonce(std::wstring_view nonce) noexcept {
    if (nonce.size() != kNonceLength) return false;
    for (const wchar_t ch : nonce) {
        if (!((ch >= L'0' && ch <= L'9') || (ch >= L'a' && ch <= L'f'))) return false;
    }
    return true;
}

// Mapping name contract (the app and the source must agree byte for byte):
//   map_name = L"Global\\PlugcamMf_" + lowercase_hex(SHA-256(nonce_ascii))
// where nonce_ascii is the 32 ASCII bytes of the 32-character lowercase hex nonce (no terminator,
// no UTF-16), giving 64 lowercase hex characters and an 81-character name. Kernel object names
// are world-listable, so the name must not reveal the nonce, which is the secret the source checks
// against: IsMapNameForNonce (security.h) rejects a name that is not this digest of the nonce.
inline constexpr size_t kMapNameDigestChars = 64;
inline constexpr size_t kMapNameLength = 17 + kMapNameDigestChars;
static_assert(kMappingPrefix.size() == 17);

}  // namespace plugcam_mf
