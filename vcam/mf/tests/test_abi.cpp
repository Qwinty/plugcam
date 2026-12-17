// Standalone tests for the Plugcam Media Foundation camera source. They compile the shipped sources
// and exercise them in-process: ABI layout, validation, the untrusted-header reader (with a fuzzer
// and a guard page), colour conversion, the sink block, the mapping, activation and an end-to-end
// stream. Run: vcam\dist\test\test_abi.exe (exit code 0 means every check passed).
#include "activate.h"
#include "frame_pixels.h"
#include "media_source.h"
#include "media_types.h"
#include "nv12_rgb32.h"
#include "security.h"
#include "shm.h"

#include <aclapi.h>
#include <mfidl.h>
#include <psapi.h>
#include <sddl.h>

#include <algorithm>
#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <random>
#include <string>
#include <thread>
#include <vector>

STDAPI DllCanUnloadNow();
STDAPI DllGetClassObject(REFCLSID clsid, REFIID iid, LPVOID* out);

using namespace plugcam_mf;

namespace {

int g_checks = 0;
int g_failures = 0;

#define CHECK(expression)                                                           \
    do {                                                                            \
        ++g_checks;                                                                 \
        if (!(expression)) {                                                        \
            ++g_failures;                                                           \
            std::fprintf(stderr, "FAIL %s:%d: %s\n", __func__, __LINE__, #expression); \
        }                                                                           \
    } while (false)

#define CHECK_HR(expression)                                                        \
    do {                                                                            \
        ++g_checks;                                                                 \
        const HRESULT check_hr = (expression);                                      \
        if (FAILED(check_hr)) {                                                     \
            ++g_failures;                                                           \
            std::fprintf(stderr, "FAIL %s:%d: %s -> 0x%08lX\n", __func__, __LINE__, #expression, \
                         static_cast<unsigned long>(check_hr));                     \
        }                                                                           \
    } while (false)

// --- Fixtures ------------------------------------------------------------------------------

// A full-size section in plain memory, zero-filled, with a no-access page right behind it so any
// read past kMappingSize faults.
class FakeMapping {
public:
    FakeMapping() {
        base_ = static_cast<uint8_t*>(
            VirtualAlloc(nullptr, kMappingSize + 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE));
        DWORD old = 0;
        if (base_) VirtualProtect(base_ + kMappingSize, 4096, PAGE_NOACCESS, &old);
    }
    ~FakeMapping() {
        if (base_) VirtualFree(base_, 0, MEM_RELEASE);
    }
    FakeMapping(const FakeMapping&) = delete;
    FakeMapping& operator=(const FakeMapping&) = delete;

    PlugcamMfHeader* header() const { return reinterpret_cast<PlugcamMfHeader*>(base_); }
    uint8_t* slot(int index) const { return base_ + (index == 0 ? kSlot0Offset : kSlot1Offset); }

private:
    uint8_t* base_ = nullptr;
};

std::shared_ptr<PlugcamMfHeader> Share(const std::shared_ptr<FakeMapping>& mapping) {
    return std::shared_ptr<PlugcamMfHeader>(mapping, mapping->header());
}

// What the app's producer does: a seqlocked frame write into the inactive slot.
void PublishFrame(PlugcamMfHeader& h, FakeMapping& mapping, uint32_t width, uint32_t height,
                  uint8_t luma, uint8_t chroma, uint32_t flags = kFrameProducerLive) {
    InterlockedIncrement64(&h.seq);
    const LONG slot = h.active_slot ^ 1;
    const auto bytes = static_cast<size_t>(Nv12Bytes(width, height));
    std::memset(mapping.slot(slot), luma, static_cast<size_t>(width) * height);
    std::memset(mapping.slot(slot) + static_cast<size_t>(width) * height, chroma,
                bytes - static_cast<size_t>(width) * height);
    h.frame_flags = flags;
    h.frame_counter++;
    h.frame_width = width;
    h.frame_height = height;
    h.y_stride = width;
    h.uv_stride = width;
    h.valid_bytes = static_cast<uint32_t>(bytes);
    h.active_slot = slot;
    InterlockedIncrement64(&h.seq);
}

void SetPreferred(PlugcamMfHeader& h, uint32_t width, uint32_t height, uint32_t num, uint32_t den) {
    InterlockedIncrement(&h.config_seq);
    h.preferred_width = width;
    h.preferred_height = height;
    h.preferred_fps_num = num;
    h.preferred_fps_den = den;
    InterlockedIncrement(&h.config_seq);
}

std::wstring GuidString(const GUID& guid) {
    wchar_t text[39]{};
    StringFromGUID2(guid, text, static_cast<int>(std::size(text)));
    return text;
}

struct Identity {
    std::wstring sid;
    std::wstring nonce;
    std::wstring map_name;
    bool usable = false;
};

std::wstring NewNonce() {
    GUID guid{};
    CoCreateGuid(&guid);
    wchar_t text[33]{};
    swprintf_s(text, L"%08lx%04x%04x%02x%02x%02x%02x%02x%02x%02x%02x", guid.Data1, guid.Data2, guid.Data3,
               guid.Data4[0], guid.Data4[1], guid.Data4[2], guid.Data4[3], guid.Data4[4], guid.Data4[5],
               guid.Data4[6], guid.Data4[7]);
    return text;
}

Identity MakeIdentity() {
    Identity id;
    HANDLE raw_token = nullptr;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw_token)) return id;
    const KernelHandle token(raw_token);
    DWORD size = 0;
    GetTokenInformation(token.get(), TokenUser, nullptr, 0, &size);
    std::vector<BYTE> user(size);
    if (!GetTokenInformation(token.get(), TokenUser, user.data(), size, &size)) return id;
    wchar_t* text = nullptr;
    if (!ConvertSidToStringSidW(reinterpret_cast<TOKEN_USER*>(user.data())->User.Sid, &text)) return id;
    id.sid = text;
    LocalFree(text);
    id.nonce = NewNonce();
    id.map_name = BuildMapNameForNonce(id.nonce, kMappingPrefix);
    id.usable = IsValidOwnerSid(id.sid);
    return id;
}

// --- Layout, GUIDs and allowlist ----------------------------------------------------------

void TestGuidsAndConstants() {
    CHECK(GuidString(CLSID_PlugcamMfSource) == L"{95018EAA-ABD3-4664-B473-F11857C814B6}");
    CHECK(GuidString(CLSID_PlugcamMfSource) == kClsidString);
    CHECK(GuidString(MF_PLUGCAM_MAP_NAME) == L"{3E9D6310-17A2-43E1-8BB7-FC83C4475F91}");
    CHECK(GuidString(MF_PLUGCAM_OWNER_SID) == L"{E41B7DB8-EF74-47A0-B4E2-66A9CCCDCA16}");
    CHECK(GuidString(MF_PLUGCAM_NONCE) == L"{4251A58D-1414-4CB4-A0FF-3FF02CAB51AA}");
    CHECK(GuidString(MF_PLUGCAM_ABI_VERSION) == L"{C3A2913E-4416-4101-BC99-3908EF47CDAC}");
    CHECK(GuidString(MF_PLUGCAM_INITIAL_SIZE) == L"{07CD6B90-E9A0-41C2-905F-5660428784C7}");
    CHECK(GuidString(MF_PLUGCAM_INITIAL_RATE) == L"{897E055C-5B65-4A78-B7AC-77CAEA5C60FE}");

    CHECK(kSlotCapacity == 12443648 && kSlot0Offset == 4096 && kSlot1Offset == 12447744);
    CHECK(kMappingSize == 24891392 && kMaxWidth == 3840 && kMaxHeight == 3840);
    CHECK(kMappingSize % 4096 == 0 && kSlotCapacity % 4096 == 0);
    CHECK(std::memcmp(kMagic, "PCMF", 4) == 0);
    CHECK(PackPair(1920, 1080) == ((1920ull << 32) | 1080));

    // Offsets measured on a real object, independent of the static_asserts.
    FakeMapping mapping;
    auto& h = *mapping.header();
    auto offset = [&](const volatile void* field) {
        return static_cast<const volatile uint8_t*>(field) - reinterpret_cast<const volatile uint8_t*>(&h);
    };
    CHECK(offset(&h.seq) == 32);
    CHECK(offset(&h.slot1_offset) == 96);
    CHECK(offset(&h.config_seq) == 104);
    CHECK(offset(&h.sink_seq) == 128);
    CHECK(offset(&h.stream_epoch) == 156);
    CHECK(offset(&h.reserved2) == 160);
}

void TestAllowlist() {
    constexpr uint32_t expected[16][2] = {
        {1280, 720}, {1920, 1080}, {2560, 1440}, {3840, 2160}, {960, 720},   {1440, 1080},
        {1920, 1440}, {2880, 2160}, {720, 720},   {1080, 1080}, {1440, 1440}, {2160, 2160},
        {720, 1280}, {1080, 1920}, {1440, 2560}, {2160, 3840},
    };
    for (int i = 0; i < 16; ++i) {
        CHECK(kAllowedSizes[i].width == expected[i][0] && kAllowedSizes[i].height == expected[i][1]);
        CHECK(IsAllowedSize(expected[i][0], expected[i][1]));
        CHECK(Nv12Bytes(expected[i][0], expected[i][1]) <= kSlotCapacity);
        CHECK(expected[i][0] <= kMaxWidth && expected[i][1] <= kMaxHeight);
        CHECK(expected[i][0] % 2 == 0 && expected[i][1] % 2 == 0);
    }
    int allowed = 0;
    for (uint32_t w = 0; w <= 4000; ++w) {
        for (uint32_t h = 0; h <= 4000; ++h) allowed += IsAllowedSize(w, h) ? 1 : 0;
    }
    CHECK(allowed == 16);
    CHECK(!IsAllowedSize(3840, 3840) && !IsAllowedSize(1920, 1081) && !IsAllowedSize(0, 0));
    CHECK(!IsAllowedSize(1080, 720) && !IsAllowedSize(4096, 2160));

    CHECK(IsAllowedRate(30, 1) && IsAllowedRate(60, 1));
    CHECK(!IsAllowedRate(24, 1) && !IsAllowedRate(30, 2) && !IsAllowedRate(0, 0) && !IsAllowedRate(60, 0));

    const PreferredMode fallback = kFallbackMode;
    CHECK(fallback.size.width == 1280 && fallback.size.height == 720);
    CHECK(fallback.rate.num == 30 && fallback.rate.den == 1);
    const PreferredMode good = SanitizeMode(2160, 3840, 60, 1);
    CHECK(good.size.width == 2160 && good.size.height == 3840 && good.rate.num == 60);
    for (const auto& bad : {SanitizeMode(1000, 1000, 30, 1), SanitizeMode(1920, 1080, 24, 1),
                            SanitizeMode(0, 0, 0, 0), SanitizeMode(1920, 1080, 30, 0)}) {
        CHECK(bad.size.width == 1280 && bad.size.height == 720 && bad.rate.num == 30 && bad.rate.den == 1);
    }
}

// --- Validation: nonce, map name, owner SID, SDDL -----------------------------------------

void TestSecurityValidation() {
    const std::wstring nonce = L"0123456789abcdef0123456789abcdef";
    CHECK(IsLowerHexNonce(nonce));
    CHECK(!IsLowerHexNonce(L"0123456789ABCDEF0123456789abcdef"));
    CHECK(!IsLowerHexNonce(L"0123456789abcdef0123456789abcde"));
    CHECK(!IsLowerHexNonce(L"0123456789abcdef0123456789abcdef0"));
    CHECK(!IsLowerHexNonce(L"0123456789abcdef0123456789abcdeg"));
    CHECK(!IsLowerHexNonce(L""));

    // The visible object name is a SHA-256 digest of the secret nonce's 32 ASCII bytes, never the
    // nonce itself. Known answers (Python: hashlib.sha256(nonce.encode("ascii")).hexdigest()).
    const std::wstring digest = L"3eb1bd439947eb762998e566ccc2e099c791118b2f40579cc4f7da2b5061b7f9";
    const std::wstring map = L"Global\\PlugcamMf_" + digest;
    CHECK(map.size() == kMapNameLength);
    CHECK(BuildMapNameForNonce(nonce, kMappingPrefix) == map);
    CHECK(BuildMapNameForNonce(L"00000000000000000000000000000000", L"Local\\PlugcamMfTest_") ==
          L"Local\\PlugcamMfTest_84e0c0eafaa95a34c293f278ac52e45ce537bab5e752a00e6959a13ae103b65a");
    CHECK(BuildMapNameForNonce(L"0123456789ABCDEF0123456789abcdef", kMappingPrefix).empty());
    CHECK(BuildMapNameForNonce(L"short", kMappingPrefix).empty());
    CHECK(IsMapNameForNonce(map, nonce));

    // The raw nonce, a nonce prefix, another nonce's digest and other prefixes are all rejected.
    const std::wstring other = L"fedcba9876543210fedcba9876543210";
    CHECK(!IsMapNameForNonce(L"Global\\PlugcamMf_" + nonce, nonce));
    CHECK(!IsMapNameForNonce(L"Global\\PlugcamMf_" + digest.substr(0, 32), nonce));
    CHECK(!IsMapNameForNonce(map, other));
    CHECK(!IsMapNameForNonce(BuildMapNameForNonce(other, kMappingPrefix), nonce));
    CHECK(!IsMapNameForNonce(L"Local\\PlugcamMf_" + digest, nonce));
    CHECK(!IsMapNameForNonce(map + L"x", nonce));
    CHECK(!IsMapNameForNonce(map.substr(0, map.size() - 1), nonce));
    CHECK(!IsMapNameForNonce(L"Global\\PlugcamMf_" + std::wstring(64, L'a'), nonce));
    CHECK(!IsMapNameForNonce(L"Global\\PlugcamMf_3EB1BD439947EB762998E566CCC2E099C791118B2F40579CC4F7DA2B5061B7F9", nonce));
    CHECK(!IsMapNameForNonce(map, L"0123456789ABCDEF0123456789abcdef"));
    CHECK(!IsMapNameForNonce(L"", nonce));

    for (const wchar_t* sid : {L"S-1-5-21-1004336348-1177238915-682003330-1001", L"S-1-5-21-1-2-3-1001",
                               L"S-1-12-1-1-2-3-4"}) {
        CHECK(IsValidOwnerSid(sid));
    }
    for (const wchar_t* sid : {
             L"", L"S", L"WD", L"Everyone", L"BA", L"SY", L"S-1-1-0", L"S-1-5-18", L"S-1-5-11",
             L"S-1-5-4", L"S-1-5-32-544", L"S-1-5-32-545", L"S-1-5-21-1-2-3",
             L"S-1-5-21-1-2-3-1001)(A;;GA;;;WD", L"S-1-5-21-1-2-3-1001;", L"S-1-5-21-1-2-3-1001 ",
             L" S-1-5-21-1-2-3-1001", L"S-1-5-21-1-2-3-1001\t", L"s-1-5-21-1-2-3-1001",
             L"S-1-5-21-01-2-3-1001", L"S-1-5-21-1-2-3-1001-", L"S-1-5-21--1-2-3-1001",
             L"S-1-5-21-1-2-3-99999999999", L"S-1-5-21-1-2-3-1001)", L"(S-1-5-21-1-2-3-1001"}) {
        CHECK(!IsValidOwnerSid(sid));
    }
    CHECK(!IsValidOwnerSid(std::wstring_view(L"S-1-5-21-1-2-3-1001\0x", 21)));
    CHECK(!IsValidOwnerSid(std::wstring(300, L'1')));

    CHECK(BuildMappingSddl(L"S-1-5-21-1-2-3-1001") == L"D:P(A;;GA;;;SY)(A;;GA;;;LS)(A;;GRGW;;;S-1-5-21-1-2-3-1001)");
    CHECK(BuildMappingSddl(L"S-1-1-0").empty());
    CHECK(BuildMappingSddl(L"S-1-5-21-1-2-3-1001)(A;;GA;;;WD").empty());
    CHECK(BuildMappingSddl(L"").empty());
}

// --- Header, reader, fuzz ------------------------------------------------------------------

void TestHeaderInit() {
    FakeMapping mapping;
    auto& h = *mapping.header();
    CHECK(!IsCompatibleHeader(h));
    InitHeader(&h, {{1920, 1080}, {60, 1}});
    CHECK(IsCompatibleHeader(h));
    CHECK(std::memcmp(h.magic, "PCMF", 4) == 0 && h.abi_version == 1 && h.header_bytes == 256);
    CHECK(h.mapping_size == kMappingSize && h.slot_capacity == kSlotCapacity);
    CHECK(h.max_width == 3840 && h.max_height == 3840 && h.format_code == 1);
    CHECK(h.slot0_offset == kSlot0Offset && h.slot1_offset == kSlot1Offset);
    CHECK(h.frame_flags == kFrameBlack && h.streaming == 0 && h.seq == 0 && h.config_seq == 0);
    CHECK(h.preferred_width == 1920 && h.preferred_height == 1080);
    CHECK(h.preferred_fps_num == 60 && h.preferred_fps_den == 1);

    // Each static field the source relies on must break compatibility on its own.
    auto breaks = [&](auto& field) {
        const auto saved = field;
        field = static_cast<std::remove_reference_t<decltype(field)>>(saved + 1);
        const bool incompatible = !IsCompatibleHeader(h);
        field = saved;
        return incompatible;
    };
    CHECK(breaks(h.abi_version) && breaks(h.header_bytes) && breaks(h.mapping_size));
    CHECK(breaks(h.slot_capacity) && breaks(h.slot0_offset) && breaks(h.slot1_offset));
    h.magic[3] = 'X';
    CHECK(!IsCompatibleHeader(h));
    h.magic[3] = 'F';
    CHECK(IsCompatibleHeader(h));
}

void TestReader() {
    auto mapping = std::make_shared<FakeMapping>();
    auto& h = *mapping->header();
    InitHeader(&h, {{1280, 720}, {30, 1}});
    std::vector<uint8_t> out(Nv12Bytes(1920, 1080));

    CHECK(!ReadFrame(nullptr, 1280, 720, out.data()));
    CHECK(!ReadFrame(&h, 1280, 720, out.data()));  // Black at creation.

    PublishFrame(h, *mapping, 1920, 1080, 100, 90);
    CHECK(ReadFrame(&h, 1920, 1080, out.data()));
    CHECK(out.front() == 100 && out[1920 * 1080 - 1] == 100 && out[1920 * 1080] == 90 && out.back() == 90);
    CHECK(!ReadFrame(&h, 1280, 720, out.data()));  // The source never scales.
    CHECK(!ReadFrame(&h, 1080, 1920, out.data()));

    PublishFrame(h, *mapping, 1920, 1080, 101, 91, kFrameProducerLive | kFrameBlack);
    CHECK(!ReadFrame(&h, 1920, 1080, out.data()));
    PublishFrame(h, *mapping, 1920, 1080, 102, 92);
    CHECK(ReadFrame(&h, 1920, 1080, out.data()) && out.front() == 102);
    CHECK(h.active_slot == 0 || h.active_slot == 1);

    const auto saved = h;  // Field-by-field breakage, one at a time.
    auto expect_black = [&](auto mutate) {
        mutate();
        const bool rejected = !ReadFrame(&h, 1920, 1080, out.data());
        h.active_slot = saved.active_slot;
        h.frame_width = saved.frame_width;
        h.frame_height = saved.frame_height;
        h.y_stride = saved.y_stride;
        h.uv_stride = saved.uv_stride;
        h.valid_bytes = saved.valid_bytes;
        h.seq = saved.seq;
        return rejected;
    };
    CHECK(expect_black([&] { h.active_slot = 2; }));
    CHECK(expect_black([&] { h.active_slot = -1; }));
    CHECK(expect_black([&] { h.frame_width = 1918; }));
    CHECK(expect_black([&] { h.frame_height = 1088; }));
    CHECK(expect_black([&] { h.y_stride = 2048; }));
    CHECK(expect_black([&] { h.uv_stride = 1919; }));
    CHECK(expect_black([&] { h.valid_bytes -= 1; }));
    CHECK(expect_black([&] { h.valid_bytes = kSlotCapacity + 1; }));
    CHECK(expect_black([&] { h.seq = h.seq | 1; }));  // Producer died mid-write.
    CHECK(ReadFrame(&h, 1920, 1080, out.data()));

    // Slot offsets in the header are untrusted: a hostile value must not redirect the read.
    h.slot0_offset = 0xFFFFFFFFFFFFull;
    h.slot1_offset = 0xFFFFFFFFFFFFull;
    CHECK(ReadFrame(&h, 1920, 1080, out.data()));
    // Sizes beyond the slot never reach memcpy.
    CHECK(!ReadFrame(&h, 3840, 3840, out.data()));
    CHECK(!ReadFrame(&h, 0, 0, out.data()));
    CHECK(!ReadFrame(&h, 65535, 65535, out.data()));
}

// A producer thread rewrites the frame at full speed while the reader runs: every accepted frame
// must be internally consistent (all one fill byte), never a mix of two writes.
void TestSeqlockNoTornFrames() {
    auto mapping = std::make_shared<FakeMapping>();
    auto& h = *mapping->header();
    InitHeader(&h, {{1280, 720}, {30, 1}});
    std::atomic<bool> stop{false};
    std::thread producer([&] {
        uint8_t value = 1;
        while (!stop.load()) {
            PublishFrame(h, *mapping, 1280, 720, value, value);
            value = static_cast<uint8_t>(value % 250 + 1);
            // The real producer idles between frames. Leave stable windows about as long as writes.
            const auto resume = std::chrono::steady_clock::now() + std::chrono::microseconds(300);
            while (std::chrono::steady_clock::now() < resume) YieldProcessor();
        }
    });
    std::vector<uint8_t> out(Nv12Bytes(1280, 720));
    int accepted = 0;
    int torn = 0;
    const auto end = std::chrono::steady_clock::now() + std::chrono::milliseconds(400);
    while (std::chrono::steady_clock::now() < end) {
        if (!ReadFrame(&h, 1280, 720, out.data())) continue;
        ++accepted;
        const uint8_t first = out.front();
        for (size_t i = 0; i < out.size(); i += 4093) {
            if (out[i] != first) {
                ++torn;
                break;
            }
        }
        if (out.back() != first) ++torn;
    }
    stop = true;
    producer.join();
    CHECK(accepted > 0);
    CHECK(torn == 0);
}

void TestPreferredMode() {
    FakeMapping mapping;
    auto& h = *mapping.header();
    InitHeader(&h, {{1920, 1080}, {30, 1}});
    PreferredMode mode = ReadPreferredMode(&h);
    CHECK(mode.size.width == 1920 && mode.size.height == 1080 && mode.rate.num == 30);

    SetPreferred(h, 2160, 3840, 60, 1);
    mode = ReadPreferredMode(&h);
    CHECK(mode.size.width == 2160 && mode.size.height == 3840 && mode.rate.num == 60);

    SetPreferred(h, 1000, 1000, 30, 1);
    mode = ReadPreferredMode(&h);
    CHECK(mode.size.width == 1280 && mode.size.height == 720 && mode.rate.num == 30);

    SetPreferred(h, 1920, 1080, 30, 1);
    InterlockedIncrement(&h.config_seq);  // Left odd: a write that never finished.
    mode = ReadPreferredMode(&h);
    CHECK(mode.size.width == 1280 && mode.size.height == 720);
    mode = ReadPreferredMode(nullptr);
    CHECK(mode.size.width == 1280 && mode.size.height == 720 && mode.rate.num == 30);
}

void TestHostileHeaderFuzz() {
    FakeMapping mapping;
    auto* header = mapping.header();
    std::mt19937_64 rng(0x504C554743414DULL);  // "PLUGCAM"
    std::vector<uint8_t> out(Nv12Bytes(3840, 2160));
    const uint32_t interesting[] = {0, 1, 2, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF, 3840, 2160, 12441600, 12443648};

    int accepted = 0;
    for (int iteration = 0; iteration < 150000; ++iteration) {
        uint8_t raw[sizeof(PlugcamMfHeader)];
        for (auto& byte : raw) byte = static_cast<uint8_t>(rng());
        std::memcpy(header, raw, sizeof(raw));
        for (int i = 0; i < 4; ++i) {
            auto* word = reinterpret_cast<uint32_t*>(reinterpret_cast<uint8_t*>(header) + 4 * (rng() % 64));
            *word = interesting[rng() % std::size(interesting)];
        }

        const auto& size = kAllowedSizes[rng() % 16];
        const auto bytes = static_cast<uint32_t>(Nv12Bytes(size.width, size.height));
        const int mode = static_cast<int>(rng() % 200);  // 0: fully valid, 1..80: one field broken.
        bool expected = false;
        if (mode == 0 || mode <= 80) {
            header->seq &= ~1LL;
            header->active_slot = static_cast<LONG>(rng() % 2);
            header->frame_flags = static_cast<uint32_t>(rng()) & ~kFrameBlack;
            header->frame_width = size.width;
            header->frame_height = size.height;
            header->y_stride = size.width;
            header->uv_stride = size.width;
            header->valid_bytes = bytes;
            expected = true;
            if (mode != 0) {
                switch (mode % 8) {
                case 0: header->seq |= 1; break;
                case 1: header->active_slot = 2 + static_cast<LONG>(rng() % 100); break;
                case 2: header->frame_flags |= kFrameBlack; break;
                case 3: header->frame_width += 2; break;
                case 4: header->frame_height += 2; break;
                case 5: header->y_stride += 1; break;
                case 6: header->uv_stride += 1; break;
                default: header->valid_bytes += 1; break;
                }
                expected = false;
            }
        } else {
            header->seq &= ~1LL;  // Random content, stable sequence: validity is just whatever it is.
        }
        const bool got = ReadFrame(header, size.width, size.height, out.data());
        if (mode == 0 || mode <= 80) CHECK(got == expected);
        if (got) ++accepted;

        const PreferredMode preferred = ReadPreferredMode(header);
        CHECK(IsAllowedSize(preferred.size.width, preferred.size.height));
        CHECK(IsAllowedRate(preferred.rate.num, preferred.rate.den));
    }
    CHECK(accepted > 100);
}

// --- Colour ---------------------------------------------------------------------------------

void ExpectPixel(const uint8_t* bgra, int red, int green, int blue, int tolerance) {
    CHECK(std::abs(bgra[2] - red) <= tolerance);
    CHECK(std::abs(bgra[1] - green) <= tolerance);
    CHECK(std::abs(bgra[0] - blue) <= tolerance);
    CHECK(bgra[3] == 255);
}

void TestColorConversion() {
    constexpr uint32_t width = 4;
    constexpr uint32_t height = 2;
    struct Yuv {
        uint8_t y, u, v;
        int r, g, b;
    };
    // BT.709 limited range primaries and the video black and white points.
    const Yuv colors[] = {
        {16, 128, 128, 0, 0, 0},       {235, 128, 128, 255, 255, 255}, {63, 102, 240, 255, 0, 0},
        {173, 42, 26, 0, 255, 0},      {32, 240, 118, 0, 0, 255},      {126, 128, 128, 128, 128, 128},
    };
    for (const auto& c : colors) {
        uint8_t nv12[width * height * 3 / 2];
        std::memset(nv12, c.y, width * height);
        for (uint32_t i = 0; i < width * height / 2; i += 2) {
            nv12[width * height + i] = c.u;
            nv12[width * height + i + 1] = c.v;
        }
        uint8_t rgb[width * height * 4];
        ConvertNv12ToRgb32(nv12, width, height, rgb);
        for (uint32_t pixel = 0; pixel < width * height; ++pixel) ExpectPixel(rgb + pixel * 4, c.r, c.g, c.b, 3);
    }

    // Chroma is shared by 2x2 luma samples, and luma varies per pixel; memory order is B,G,R,X.
    uint8_t nv12[width * height * 3 / 2] = {16, 235, 16, 235, 235, 16, 235, 16, 128, 128, 128, 128};
    uint8_t rgb[width * height * 4];
    ConvertNv12ToRgb32(nv12, width, height, rgb);
    ExpectPixel(rgb + 0, 0, 0, 0, 1);
    ExpectPixel(rgb + 4, 255, 255, 255, 1);
    ExpectPixel(rgb + 16 + 0, 255, 255, 255, 1);
    ExpectPixel(rgb + 16 + 4, 0, 0, 0, 1);

    uint8_t black_nv12[width * height * 3 / 2];
    FillBlackNv12(black_nv12, width, height);
    CHECK(black_nv12[0] == 16 && black_nv12[width * height - 1] == 16);
    CHECK(black_nv12[width * height] == 128 && black_nv12[sizeof(black_nv12) - 1] == 128);
    uint8_t black_rgb[width * height * 4];
    std::memset(black_rgb, 0xAB, sizeof(black_rgb));
    FillBlackRgb32(black_rgb, width, height);
    CHECK(std::all_of(std::begin(black_rgb), std::end(black_rgb), [](uint8_t b) { return b == 0; }));
}

// --- Sink block -----------------------------------------------------------------------------

void TestSinkBlock() {
    FakeMapping mapping;
    auto& h = *mapping.header();
    InitHeader(&h, {{1280, 720}, {30, 1}});

    const uint32_t first = PublishStreamStart(&h, {1920, 1080, 30, 1, kSubtypeNv12});
    CHECK(first == 1 && h.streaming == 1 && h.stream_epoch == 1);
    CHECK(h.active_width == 1920 && h.active_height == 1080);
    CHECK(h.active_fps_num == 30 && h.active_fps_den == 1 && h.active_subtype == kSubtypeNv12);
    CHECK((h.sink_seq & 1) == 0);

    PublishStreamStop(&h, first);
    CHECK(h.streaming == 0 && (h.sink_seq & 1) == 0);

    const uint32_t second = PublishStreamStart(&h, {1080, 1920, 60, 1, kSubtypeRgb32});
    CHECK(second == 2 && h.streaming == 1 && h.active_subtype == kSubtypeRgb32 && h.active_fps_num == 60);
    PublishStreamStop(&h, first);  // A stale stop from the older stream must not end the new one.
    CHECK(h.streaming == 1);
    PublishStreamStop(&h, second);
    CHECK(h.streaming == 0);

    // The producer owns the other blocks; the sink writer never touches them.
    PublishFrame(h, mapping, 1280, 720, 50, 60);
    const auto counter = h.frame_counter;
    PublishStreamStart(&h, {1280, 720, 30, 1, kSubtypeNv12});
    CHECK(h.frame_counter == counter && h.preferred_width == 1280 && h.frame_width == 1280);

    // A producer that leaves sink_seq odd cannot hang the Frame Server.
    h.sink_seq = 7;
    const auto begin = std::chrono::steady_clock::now();
    CHECK(PublishStreamStart(&h, {1280, 720, 30, 1, kSubtypeNv12}) == 0);
    PublishStreamStop(&h, 1);
    CHECK(std::chrono::steady_clock::now() - begin < std::chrono::seconds(1));
    CHECK(PublishStreamStart(nullptr, {1280, 720, 30, 1, kSubtypeNv12}) == 0);
    PublishStreamStop(nullptr, 1);
}

// --- Mapping --------------------------------------------------------------------------------

bool PageResident(const void* address) {
    PSAPI_WORKING_SET_EX_INFORMATION info{};
    info.VirtualAddress = const_cast<void*>(address);
    return QueryWorkingSetEx(GetCurrentProcess(), &info, sizeof(info)) && info.VirtualAttributes.Valid;
}

void TestMapping() {
    const Identity id = MakeIdentity();
    if (!id.usable) {
        std::puts("  SKIP TestMapping: process token SID is not an account SID");
        return;
    }
    const std::wstring name = L"Local\\PlugcamMfTest_" + id.nonce;
    const std::wstring sddl = BuildMappingSddl(id.sid);

    std::shared_ptr<ShmMapping> first;
    CHECK_HR(ShmMapping::Open(name.c_str(), sddl, {{1920, 1080}, {60, 1}}, first));
    if (!first) return;
    auto* h = first->header();
    CHECK(IsCompatibleHeader(*h));
    CHECK(h->preferred_width == 1920 && h->preferred_fps_num == 60 && h->frame_flags == kFrameBlack);
    CHECK(h->streaming == 0);

    // Idle cost is one page: the slots were never touched, so they are not resident.
    CHECK(PageResident(h));
    CHECK(!PageResident(reinterpret_cast<uint8_t*>(h) + kSlot0Offset));
    CHECK(!PageResident(reinterpret_cast<uint8_t*>(h) + kSlot1Offset));

    // A reopened section keeps what the producer configured and is not reinitialized.
    SetPreferred(*h, 1440, 2560, 30, 1);
    h->frame_counter = 77;
    std::shared_ptr<ShmMapping> reopened;
    const HRESULT reopen_hr = ShmMapping::Open(name.c_str(), sddl, {{1280, 720}, {30, 1}}, reopened);
    if (SUCCEEDED(reopen_hr)) {
        CHECK(reopened->header()->preferred_width == 1440 && reopened->header()->preferred_height == 2560);
        CHECK(reopened->header()->frame_counter == 77);
    } else {
        // The owner token is not LocalService, so reopening can be denied here; the production
        // caller is LocalService, which the DACL grants full access.
        CHECK(reopen_hr == E_ACCESSDENIED);
    }

    // An existing section from someone else with a foreign header is refused, not adopted.
    const std::wstring foreign_name = L"Local\\PlugcamMfTestForeign_" + id.nonce;
    const KernelHandle foreign(
        CreateFileMappingW(INVALID_HANDLE_VALUE, nullptr, PAGE_READWRITE, 0, kMappingSize, foreign_name.c_str()));
    CHECK(foreign != nullptr);
    std::shared_ptr<ShmMapping> refused;
    CHECK(ShmMapping::Open(foreign_name.c_str(), sddl, {{1280, 720}, {30, 1}}, refused) ==
          HRESULT_FROM_WIN32(ERROR_INVALID_DATA));
    CHECK(!refused);

    const std::wstring small_name = L"Local\\PlugcamMfTestSmall_" + id.nonce;
    const KernelHandle tiny(
        CreateFileMappingW(INVALID_HANDLE_VALUE, nullptr, PAGE_READWRITE, 0, 4096, small_name.c_str()));
    CHECK(tiny != nullptr);
    CHECK(FAILED(ShmMapping::Open(small_name.c_str(), sddl, {{1280, 720}, {30, 1}}, refused)));
    CHECK(!refused);

    CHECK(FAILED(ShmMapping::Open(name.c_str(), L"not sddl", {{1280, 720}, {30, 1}}, refused)));
}

void TestMappingDacl() {
    const Identity id = MakeIdentity();
    if (!id.usable) {
        std::puts("  SKIP TestMappingDacl: process token SID is not an account SID");
        return;
    }
    const std::wstring name = L"Local\\PlugcamMfTestDacl_" + id.nonce;
    PSECURITY_DESCRIPTOR descriptor = nullptr;
    const std::wstring sddl = BuildMappingSddl(id.sid);
    CHECK(ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.c_str(), SDDL_REVISION_1, &descriptor, nullptr));
    BOOL present = FALSE;
    BOOL defaulted = FALSE;
    PACL dacl = nullptr;
    CHECK(GetSecurityDescriptorDacl(descriptor, &present, &dacl, &defaulted) && present && dacl);
    CHECK(dacl && dacl->AceCount == 3);
    SECURITY_DESCRIPTOR_CONTROL control = 0;
    DWORD revision = 0;
    CHECK(GetSecurityDescriptorControl(descriptor, &control, &revision));
    CHECK((control & SE_DACL_PROTECTED) != 0);  // No inherited ACEs, no Everyone.
    bool has_world = false;
    for (DWORD i = 0; dacl && i < dacl->AceCount; ++i) {
        void* ace = nullptr;
        GetAce(dacl, i, &ace);
        auto* allowed = static_cast<ACCESS_ALLOWED_ACE*>(ace);
        has_world |= IsWellKnownSid(&allowed->SidStart, WinWorldSid) != FALSE;
    }
    CHECK(!has_world);
    LocalFree(descriptor);

    // The live section carries the same three entries.
    std::shared_ptr<ShmMapping> mapping;
    CHECK_HR(ShmMapping::Open(name.c_str(), sddl, {{1280, 720}, {30, 1}}, mapping));
    const KernelHandle probe(OpenFileMappingW(FILE_MAP_READ | READ_CONTROL, FALSE, name.c_str()));
    CHECK(probe != nullptr);
    if (!probe) return;
    PACL live = nullptr;
    PSECURITY_DESCRIPTOR live_descriptor = nullptr;
    CHECK(GetSecurityInfo(probe.get(), SE_KERNEL_OBJECT, DACL_SECURITY_INFORMATION, nullptr, nullptr, &live,
                          nullptr, &live_descriptor) == ERROR_SUCCESS);
    CHECK(live && live->AceCount == 3);
    LocalFree(live_descriptor);
}

// --- Activation -----------------------------------------------------------------------------

void FillAttributes(IMFAttributes& attributes, const Identity& id, uint32_t width, uint32_t height,
                    uint32_t num, uint32_t den) {
    CHECK_HR(attributes.SetString(MF_PLUGCAM_MAP_NAME, id.map_name.c_str()));
    CHECK_HR(attributes.SetString(MF_PLUGCAM_OWNER_SID, id.sid.c_str()));
    CHECK_HR(attributes.SetString(MF_PLUGCAM_NONCE, id.nonce.c_str()));
    CHECK_HR(attributes.SetUINT32(MF_PLUGCAM_ABI_VERSION, kAbiVersion));
    CHECK_HR(attributes.SetUINT64(MF_PLUGCAM_INITIAL_SIZE, PackPair(width, height)));
    CHECK_HR(attributes.SetUINT64(MF_PLUGCAM_INITIAL_RATE, PackPair(num, den)));
}

bool GlobalSectionExists(const std::wstring& name) {
    const KernelHandle section(OpenFileMappingW(FILE_MAP_READ, FALSE, name.c_str()));
    return section != nullptr;
}

void TestActivationFailsClosed() {
    Identity id = MakeIdentity();
    if (!id.usable) {
        std::puts("  SKIP TestActivationFailsClosed: process token SID is not an account SID");
        return;
    }
    auto activate = [&](IMFAttributes& attributes, DWORD session) {
        ComPtr<IMFMediaSourceEx> source;
        const HRESULT hr = ActivateSource(attributes, session, &source);
        if (SUCCEEDED(hr)) source->Shutdown();
        return hr;
    };
    auto fresh = [&](uint32_t width = 1920, uint32_t height = 1080, uint32_t num = 30, uint32_t den = 1) {
        ComPtr<IMFAttributes> attributes;
        MFCreateAttributes(&attributes, 8);
        FillAttributes(*attributes.Get(), id, width, height, num, den);
        return attributes;
    };

    CHECK_HR(activate(*fresh().Get(), 1));
    CHECK(activate(*fresh(2160, 3840, 60, 1).Get(), 1) == S_OK);

    // Each attribute missing: E_INVALIDARG, in Session 0 and 1 alike, before any mapping call.
    for (const GUID* key : {&MF_PLUGCAM_MAP_NAME, &MF_PLUGCAM_OWNER_SID, &MF_PLUGCAM_NONCE, &MF_PLUGCAM_ABI_VERSION,
                            &MF_PLUGCAM_INITIAL_SIZE, &MF_PLUGCAM_INITIAL_RATE}) {
        auto attributes = fresh();
        attributes->DeleteItem(*key);
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        CHECK(activate(*attributes.Get(), 0) == E_INVALIDARG);
    }
    {  // Wrong attribute types.
        auto attributes = fresh();
        attributes->SetString(MF_PLUGCAM_ABI_VERSION, L"1");
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        attributes = fresh();
        attributes->SetUINT32(MF_PLUGCAM_INITIAL_SIZE, 1920);
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
    }
    {
        auto attributes = fresh();
        attributes->SetUINT32(MF_PLUGCAM_ABI_VERSION, 2);
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        attributes = fresh();
        attributes->SetString(MF_PLUGCAM_NONCE, L"0123456789ABCDEF0123456789abcdef");
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        attributes = fresh();
        attributes->SetString(MF_PLUGCAM_MAP_NAME, BuildMapNameForNonce(std::wstring(32, L'a'), kMappingPrefix).c_str());
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        // B1: another user copies the world-visible name from the kernel object namespace and guesses
        // the nonce. None of these may reach CreateFileMappingW, in either session.
        const std::wstring visible = id.map_name;
        const std::wstring visible_digest = visible.substr(kMappingPrefix.size());
        for (const std::wstring& guess : {id.nonce.substr(0, 16) + id.nonce.substr(0, 16),
                                          visible_digest.substr(0, 32), visible_digest.substr(32), NewNonce(),
                                          std::wstring(32, L'0')}) {
            attributes = fresh();
            attributes->SetString(MF_PLUGCAM_NONCE, guess.c_str());
            CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
            CHECK(activate(*attributes.Get(), 0) == E_INVALIDARG);
        }
        attributes = fresh();  // The raw nonce as the name suffix: the pre-fix naming scheme.
        attributes->SetString(MF_PLUGCAM_MAP_NAME, (std::wstring(kMappingPrefix) + id.nonce).c_str());
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        CHECK(activate(*attributes.Get(), 0) == E_INVALIDARG);
        attributes = fresh();  // Another user's own nonce with the victim's visible name.
        attributes->SetString(MF_PLUGCAM_NONCE, NewNonce().c_str());
        attributes->SetString(MF_PLUGCAM_MAP_NAME, visible.c_str());
        CHECK(activate(*attributes.Get(), 0) == E_INVALIDARG);
        attributes = fresh();
        attributes->SetString(MF_PLUGCAM_MAP_NAME, (L"Local\\PlugcamMf_" + id.nonce).c_str());
        CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
        for (const wchar_t* sid : {L"S-1-1-0", L"WD", L"S-1-5-18", L"S-1-5-21-1-2-3-1001)(A;;GA;;;WD", L""}) {
            attributes = fresh();
            attributes->SetString(MF_PLUGCAM_OWNER_SID, sid);
            CHECK(activate(*attributes.Get(), 1) == E_INVALIDARG);
            CHECK(activate(*attributes.Get(), 0) == E_INVALIDARG);
        }
        CHECK(activate(*fresh(1920, 1081).Get(), 1) == E_INVALIDARG);
        CHECK(activate(*fresh(3840, 3840).Get(), 1) == E_INVALIDARG);
        CHECK(activate(*fresh(1920, 1080, 24, 1).Get(), 1) == E_INVALIDARG);
        CHECK(activate(*fresh(1920, 1080, 30, 2).Get(), 1) == E_INVALIDARG);
        CHECK(activate(*fresh(0, 0, 0, 0).Get(), 1) == E_INVALIDARG);
    }
    CHECK(!GlobalSectionExists(id.map_name));  // Session 1 and every rejection never created it.

    // Session 0 with valid attributes: the Frame Server creates and initializes the section. An
    // unprivileged developer token cannot create Global\ names, which is accepted and reported.
    ComPtr<IMFMediaSourceEx> source;
    const HRESULT hr = ActivateSource(*fresh(1440, 2560, 30, 1).Get(), 0, &source);
    if (SUCCEEDED(hr)) {
        const KernelHandle section(OpenFileMappingW(FILE_MAP_READ, FALSE, id.map_name.c_str()));
        CHECK(section != nullptr);
        if (section) {
            const auto* view = static_cast<const PlugcamMfHeader*>(MapViewOfFile(section.get(), FILE_MAP_READ, 0, 0, kMappingSize));
            CHECK(view != nullptr);
            if (view) {
                CHECK(IsCompatibleHeader(*view));
                CHECK(view->preferred_width == 1440 && view->preferred_height == 2560);
                UnmapViewOfFile(view);
            }
        }
        source->Shutdown();
    } else {
        CHECK(hr == E_ACCESSDENIED || hr == HRESULT_FROM_WIN32(ERROR_PRIVILEGE_NOT_HELD));
        std::puts("  NOTE Session-0 mapping path denied: token lacks SeCreateGlobalPrivilege (run elevated to cover it)");
    }
}

void TestClassFactoryAndActivateObject() {
    Identity id = MakeIdentity();
    if (!id.usable) {
        std::puts("  SKIP TestClassFactoryAndActivateObject: process token SID is not an account SID");
        return;
    }
    CHECK(DllCanUnloadNow() == S_OK);
    ComPtr<IClassFactory> factory;
    CHECK(DllGetClassObject(GUID_NULL, IID_PPV_ARGS(&factory)) == CLASS_E_CLASSNOTAVAILABLE);
    CHECK(!factory);
    CHECK_HR(DllGetClassObject(CLSID_PlugcamMfSource, IID_PPV_ARGS(&factory)));
    CHECK(DllCanUnloadNow() == S_FALSE);
    if (!factory) return;

    ComPtr<IMFActivate> activate;
    ComPtr<IMFMediaSourceEx> source;
    CHECK(factory->CreateInstance(nullptr, IID_PPV_ARGS(&source)) == E_NOINTERFACE);
    CHECK(factory->CreateInstance(reinterpret_cast<IUnknown*>(factory.Get()), IID_PPV_ARGS(&activate)) ==
          CLASS_E_NOAGGREGATION);
    CHECK_HR(factory->CreateInstance(nullptr, IID_PPV_ARGS(&activate)));
    if (!activate) return;

    ComPtr<IMFAttributes> attributes;
    CHECK_HR(activate.As(&attributes));
    CHECK(activate->ActivateObject(IID_PPV_ARGS(&source)) == E_INVALIDARG);  // Nothing set yet.
    CHECK(!source);
    FillAttributes(*attributes.Get(), id, 1920, 1080, 30, 1);

    DWORD session = 0;
    ProcessIdToSessionId(GetCurrentProcessId(), &session);
    const HRESULT hr = activate->ActivateObject(IID_PPV_ARGS(&source));
    if (session != 0) {
        CHECK_HR(hr);  // The probe path: a working source, no mapping.
        CHECK(!GlobalSectionExists(id.map_name));
    } else {
        CHECK(SUCCEEDED(hr) || hr == E_ACCESSDENIED || hr == HRESULT_FROM_WIN32(ERROR_PRIVILEGE_NOT_HELD));
    }
    if (source) source->Shutdown();
    source.Reset();
    CHECK_HR(activate->ShutdownObject());
    CHECK_HR(activate->DetachObject());
    attributes.Reset();
    activate.Reset();
    factory.Reset();
    CHECK(DllCanUnloadNow() == S_OK);
}

// --- Media types ----------------------------------------------------------------------------

UINT32 U32(IMFAttributes& attributes, REFGUID key) {
    UINT32 value = 0xDEADBEEF;
    attributes.GetUINT32(key, &value);
    return value;
}

void ExpectMediaType(IMFMediaType& type, bool nv12, uint32_t width, uint32_t height, uint32_t num,
                     uint32_t den) {
    GUID subtype{};
    CHECK_HR(type.GetGUID(MF_MT_SUBTYPE, &subtype));
    CHECK(subtype == (nv12 ? MFVideoFormat_NV12 : MFVideoFormat_RGB32));
    GUID major{};
    type.GetGUID(MF_MT_MAJOR_TYPE, &major);
    CHECK(major == MFMediaType_Video);
    UINT32 w = 0, h = 0, n = 0, d = 0;
    MFGetAttributeSize(&type, MF_MT_FRAME_SIZE, &w, &h);
    MFGetAttributeRatio(&type, MF_MT_FRAME_RATE, &n, &d);
    CHECK(w == width && h == height && n == num && d == den);
    CHECK(U32(type, MF_MT_DEFAULT_STRIDE) == (nv12 ? width : width * 4));
    CHECK(U32(type, MF_MT_SAMPLE_SIZE) == (nv12 ? width * height * 3 / 2 : width * height * 4));
    CHECK(U32(type, MF_MT_FIXED_SIZE_SAMPLES) == TRUE);
    CHECK(U32(type, MF_MT_ALL_SAMPLES_INDEPENDENT) == TRUE);
    CHECK(U32(type, MF_MT_INTERLACE_MODE) == MFVideoInterlace_Progressive);
    MFGetAttributeRatio(&type, MF_MT_PIXEL_ASPECT_RATIO, &n, &d);
    CHECK(n == 1 && d == 1);
    if (nv12) {
        CHECK(U32(type, MF_MT_YUV_MATRIX) == MFVideoTransferMatrix_BT709);
        CHECK(U32(type, MF_MT_VIDEO_PRIMARIES) == MFVideoPrimaries_BT709);
        CHECK(U32(type, MF_MT_TRANSFER_FUNCTION) == MFVideoTransFunc_709);
        CHECK(U32(type, MF_MT_VIDEO_NOMINAL_RANGE) == MFNominalRange_16_235);
    }
}

struct Advertised {
    bool nv12;
    uint32_t width, height, num, den;
};

void ExpectAdvertised(IMFMediaTypeHandler& handler, std::initializer_list<Advertised> expected) {
    DWORD count = 0;
    CHECK_HR(handler.GetMediaTypeCount(&count));
    CHECK(count == expected.size());
    DWORD index = 0;
    for (const auto& want : expected) {
        ComPtr<IMFMediaType> type;
        CHECK_HR(handler.GetMediaTypeByIndex(index++, &type));
        if (type) ExpectMediaType(*type.Get(), want.nv12, want.width, want.height, want.num, want.den);
    }
    ComPtr<IMFMediaType> beyond;
    CHECK(handler.GetMediaTypeByIndex(static_cast<DWORD>(expected.size()), &beyond) == MF_E_NO_MORE_TYPES);
}

void TestMediaTypeHandler() {
    auto mapping = std::make_shared<FakeMapping>();
    auto& h = *mapping->header();
    InitHeader(&h, {{1920, 1080}, {30, 1}});

    ComPtr<IMFStreamDescriptor> descriptor;
    CHECK_HR(CreateStreamDescriptor(Share(mapping), &descriptor));
    if (!descriptor) return;
    ComPtr<IMFMediaTypeHandler> handler;
    CHECK_HR(descriptor->GetMediaTypeHandler(&handler));
    if (!handler) return;

    DWORD id = 99;
    CHECK_HR(descriptor->GetStreamIdentifier(&id));
    CHECK(id == 0);
    CHECK(U32(*descriptor.Get(), MF_DEVICESTREAM_STREAM_ID) == 0);
    CHECK(U32(*descriptor.Get(), MF_DEVICESTREAM_FRAMESERVER_SHARED) == 1);
    CHECK(U32(*descriptor.Get(), MF_DEVICESTREAM_ATTRIBUTE_FRAMESOURCE_TYPES) == MFFrameSourceTypes_Color);
    GUID major{};
    CHECK_HR(handler->GetMajorType(&major));
    CHECK(major == MFMediaType_Video);

    // NV12 first, then RGB32, at the producer's preferred mode.
    ExpectAdvertised(*handler.Get(), {{true, 1920, 1080, 30, 1}, {false, 1920, 1080, 30, 1}});

    // The producer changes its mind: the very same handler reflects it on the next call.
    SetPreferred(h, 2160, 3840, 60, 1);
    ExpectAdvertised(*handler.Get(), {{true, 2160, 3840, 60, 1},
                                      {false, 2160, 3840, 60, 1},
                                      {true, 2160, 3840, 30, 1},
                                      {false, 2160, 3840, 30, 1}});
    SetPreferred(h, 720, 1280, 30, 1);
    ExpectAdvertised(*handler.Get(), {{true, 720, 1280, 30, 1}, {false, 720, 1280, 30, 1}});

    // Anything outside the allowlist, a torn config or a missing header advertises the fallback.
    SetPreferred(h, 1000, 1000, 30, 1);
    ExpectAdvertised(*handler.Get(), {{true, 1280, 720, 30, 1}, {false, 1280, 720, 30, 1}});
    SetPreferred(h, 1920, 1080, 24, 1);
    ExpectAdvertised(*handler.Get(), {{true, 1280, 720, 30, 1}, {false, 1280, 720, 30, 1}});
    SetPreferred(h, 1920, 1080, 30, 1);
    InterlockedIncrement(&h.config_seq);
    ExpectAdvertised(*handler.Get(), {{true, 1280, 720, 30, 1}, {false, 1280, 720, 30, 1}});
    InterlockedIncrement(&h.config_seq);
    ExpectAdvertised(*handler.Get(), {{true, 1920, 1080, 30, 1}, {false, 1920, 1080, 30, 1}});

    ComPtr<IMFStreamDescriptor> detached;
    CHECK_HR(CreateStreamDescriptor(nullptr, &detached));
    ComPtr<IMFMediaTypeHandler> detached_handler;
    CHECK_HR(detached->GetMediaTypeHandler(&detached_handler));
    ExpectAdvertised(*detached_handler.Get(), {{true, 1280, 720, 30, 1}, {false, 1280, 720, 30, 1}});

    // Any allowlisted mode can be selected, advertised or not; nothing else can.
    ComPtr<IMFMediaType> type;
    CHECK_HR(MakeMediaType({false, 2560, 1440, 60, 1}, &type));
    CHECK_HR(handler->IsMediaTypeSupported(type.Get(), nullptr));
    CHECK_HR(handler->SetCurrentMediaType(type.Get()));
    ComPtr<IMFMediaType> current;
    CHECK_HR(handler->GetCurrentMediaType(&current));
    if (current) ExpectMediaType(*current.Get(), false, 2560, 1440, 60, 1);
    CHECK(current.Get() != type.Get());

    ComPtr<IMFMediaType> bad;
    CHECK_HR(MakeMediaType({true, 1280, 720, 30, 1}, &bad));
    CHECK_HR(MFSetAttributeSize(bad.Get(), MF_MT_FRAME_SIZE, 1000, 1000));
    CHECK(handler->IsMediaTypeSupported(bad.Get(), nullptr) == MF_E_INVALIDMEDIATYPE);
    CHECK(handler->SetCurrentMediaType(bad.Get()) == MF_E_INVALIDMEDIATYPE);
    CHECK_HR(MakeMediaType({true, 1280, 720, 30, 1}, &bad));
    CHECK_HR(MFSetAttributeRatio(bad.Get(), MF_MT_FRAME_RATE, 24, 1));
    CHECK(handler->SetCurrentMediaType(bad.Get()) == MF_E_INVALIDMEDIATYPE);
    CHECK_HR(MakeMediaType({true, 1280, 720, 30, 1}, &bad));
    CHECK_HR(bad->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_YUY2));
    CHECK(handler->SetCurrentMediaType(bad.Get()) == MF_E_INVALIDMEDIATYPE);
    CHECK_HR(handler->GetCurrentMediaType(&current));
    if (current) ExpectMediaType(*current.Get(), false, 2560, 1440, 60, 1);  // Unchanged by the rejects.

    // Every allowlisted size and rate parses; the media type maps back to the same mode.
    for (const auto& size : kAllowedSizes) {
        for (const auto& rate : kAllowedRates) {
            for (const bool nv12 : {true, false}) {
                ComPtr<IMFMediaType> each;
                CHECK_HR(MakeMediaType({nv12, size.width, size.height, rate.num, rate.den}, &each));
                MediaMode parsed{};
                CHECK(ParseMediaType(*each.Get(), parsed));
                CHECK(parsed.nv12 == nv12 && parsed.width == size.width && parsed.height == size.height);
                CHECK(parsed.fps_num == rate.num && parsed.fps_den == rate.den);
            }
        }
    }

    // The handler advertises every allowlisted shape at the current preferred rate, and the
    // same handler follows each in-place preference update without recreating the source.
    for (const auto& size : kAllowedSizes) {
        for (const auto& rate : kAllowedRates) {
            SetPreferred(h, size.width, size.height, rate.num, rate.den);
            if (rate.num == 60) {
                ExpectAdvertised(*handler.Get(), {{true, size.width, size.height, 60, 1},
                                                  {false, size.width, size.height, 60, 1},
                                                  {true, size.width, size.height, 30, 1},
                                                  {false, size.width, size.height, 30, 1}});
            } else {
                ExpectAdvertised(*handler.Get(), {{true, size.width, size.height, 30, 1},
                                                  {false, size.width, size.height, 30, 1}});
            }
        }
    }
}

// --- End-to-end stream ----------------------------------------------------------------------

bool NextEvent(IMFMediaEventGenerator& generator, MediaEventType expected, IMFMediaEvent** out = nullptr) {
    const auto deadline = GetTickCount64() + 5000;
    ComPtr<IMFMediaEvent> event;
    for (;;) {
        const HRESULT hr = generator.GetEvent(MF_EVENT_FLAG_NO_WAIT, &event);
        if (hr != MF_E_NO_EVENTS_AVAILABLE) {
            CHECK_HR(hr);
            if (FAILED(hr)) return false;
            break;
        }
        if (GetTickCount64() >= deadline) {
            CHECK(!"timed out waiting for a media event");
            return false;
        }
        Sleep(1);
    }
    MediaEventType type = MEUnknown;
    HRESULT status = E_FAIL;
    event->GetType(&type);
    event->GetStatus(&status);
    CHECK(type == expected);
    CHECK_HR(status);
    if (out) *out = event.Detach();
    return type == expected;
}

struct Frame {
    int64_t time = 0;
    int64_t duration = 0;
    bool discontinuity = false;
    std::vector<uint8_t> bytes;
};

struct Running {
    ComPtr<IMFMediaSourceEx> source;
    ComPtr<IMFPresentationDescriptor> presentation;
    ComPtr<IMFMediaTypeHandler> handler;
    ComPtr<IMFMediaStream2> stream;
    ~Running() {
        if (source) source->Shutdown();
    }

    bool Open(std::shared_ptr<PlugcamMfHeader> header) {
        CHECK_HR(CreateMediaSource(std::move(header), &source));
        if (!source) return false;
        CHECK_HR(source->CreatePresentationDescriptor(&presentation));
        DWORD count = 0;
        CHECK_HR(presentation->GetStreamDescriptorCount(&count));
        CHECK(count == 1);
        BOOL selected = FALSE;
        ComPtr<IMFStreamDescriptor> descriptor;
        CHECK_HR(presentation->GetStreamDescriptorByIndex(0, &selected, &descriptor));
        CHECK(selected);
        CHECK_HR(descriptor->GetMediaTypeHandler(&handler));
        return handler != nullptr;
    }

    bool StartWith(IMFMediaType* type) {
        CHECK_HR(handler->SetCurrentMediaType(type));
        PROPVARIANT position{};
        CHECK_HR(source->Start(presentation.Get(), &GUID_NULL, &position));
        ComPtr<IMFMediaEvent> announced;
        if (!NextEvent(*source.Get(), stream ? MEUpdatedStream : MENewStream, &announced)) return false;
        if (!NextEvent(*source.Get(), MESourceStarted)) return false;
        PROPVARIANT value{};
        CHECK_HR(announced->GetValue(&value));
        ComPtr<IMFMediaStream2> announced_stream;
        if (value.vt == VT_UNKNOWN) CHECK_HR(value.punkVal->QueryInterface(IID_PPV_ARGS(&announced_stream)));
        PropVariantClear(&value);
        if (!announced_stream) return false;
        stream = announced_stream;
        return NextEvent(*stream.Get(), MEStreamStarted);
    }

    bool Pull(Frame& frame) {
        CHECK_HR(stream->RequestSample(nullptr));
        ComPtr<IMFMediaEvent> event;
        if (!NextEvent(*stream.Get(), MEMediaSample, &event)) return false;
        PROPVARIANT value{};
        CHECK_HR(event->GetValue(&value));
        ComPtr<IMFSample> sample;
        if (value.vt == VT_UNKNOWN) value.punkVal->QueryInterface(IID_PPV_ARGS(&sample));
        PropVariantClear(&value);
        CHECK(sample != nullptr);
        if (!sample) return false;
        sample->GetSampleTime(&frame.time);
        sample->GetSampleDuration(&frame.duration);
        UINT32 discontinuity = 0;
        sample->GetUINT32(MFSampleExtension_Discontinuity, &discontinuity);
        frame.discontinuity = discontinuity != 0;
        ComPtr<IMFMediaBuffer> buffer;
        CHECK_HR(sample->ConvertToContiguousBuffer(&buffer));
        BYTE* data = nullptr;
        DWORD length = 0;
        CHECK_HR(buffer->Lock(&data, nullptr, &length));
        frame.bytes.assign(data, data + length);
        buffer->Unlock();
        return true;
    }
};

bool AllEqual(const uint8_t* begin, size_t count, uint8_t value) {
    return std::all_of(begin, begin + count, [value](uint8_t b) { return b == value; });
}

void ExpectNv12Fill(const Frame& frame, uint32_t width, uint32_t height, uint8_t luma, uint8_t chroma) {
    const size_t y_bytes = static_cast<size_t>(width) * height;
    CHECK(frame.bytes.size() == y_bytes * 3 / 2);
    if (frame.bytes.size() != y_bytes * 3 / 2) return;
    CHECK(AllEqual(frame.bytes.data(), y_bytes, luma));
    CHECK(AllEqual(frame.bytes.data() + y_bytes, y_bytes / 2, chroma));
}

void TestStreamingEndToEnd() {
    auto mapping = std::make_shared<FakeMapping>();
    auto& h = *mapping->header();
    InitHeader(&h, {{1920, 1080}, {30, 1}});

    Running run;
    if (!run.Open(Share(mapping))) return;
    CHECK(h.streaming == 0);

    DWORD characteristics = 0;
    CHECK_HR(run.source->GetCharacteristics(&characteristics));
    CHECK(characteristics == MFMEDIASOURCE_IS_LIVE);
    ComPtr<IMFAttributes> stream_attributes;
    CHECK(run.source->GetStreamAttributes(1, &stream_attributes) == MF_E_INVALIDSTREAMNUMBER);
    CHECK_HR(run.source->GetStreamAttributes(0, &stream_attributes));
    ComPtr<IMFGetService> services;
    CHECK_HR(run.source.As(&services));
    ComPtr<IMFMediaSourceEx> from_service;
    CHECK(services->GetService(GUID_NULL, IID_PPV_ARGS(&from_service)) == MF_E_UNSUPPORTED_SERVICE);
    CHECK_HR(services->GetService(MF_MEDIASOURCE_SERVICE, IID_PPV_ARGS(&from_service)));
    CHECK(from_service.Get() == run.source.Get());

    // NV12 1080p30. With no producer frame the stream is clean black.
    ComPtr<IMFMediaType> type;
    CHECK_HR(run.handler->GetMediaTypeByIndex(0, &type));
    if (!run.StartWith(type.Get())) return;
    CHECK(h.streaming == 1 && h.stream_epoch == 1);
    CHECK(h.active_width == 1920 && h.active_height == 1080);
    CHECK(h.active_fps_num == 30 && h.active_fps_den == 1 && h.active_subtype == kSubtypeNv12);

    Frame frame;
    const auto begin = std::chrono::steady_clock::now();
    std::vector<Frame> frames(8);
    for (auto& f : frames) {
        if (!run.Pull(f)) return;
    }
    const auto elapsed = std::chrono::steady_clock::now() - begin;
    CHECK(frames.front().discontinuity && !frames.back().discontinuity);
    for (size_t i = 0; i < frames.size(); ++i) {
        CHECK(frames[i].duration == 333333);
        ExpectNv12Fill(frames[i], 1920, 1080, 16, 128);
        if (i) CHECK(frames[i].time > frames[i - 1].time);
    }
    CHECK(elapsed > std::chrono::milliseconds(150));  // Paced at 30 fps, not free-running.

    PublishFrame(h, *mapping, 1920, 1080, 100, 90);
    if (!run.Pull(frame)) return;
    ExpectNv12Fill(frame, 1920, 1080, 100, 90);
    PublishFrame(h, *mapping, 1280, 720, 70, 70);  // Wrong size for the negotiated mode: black.
    if (!run.Pull(frame)) return;
    ExpectNv12Fill(frame, 1920, 1080, 16, 128);
    PublishFrame(h, *mapping, 1920, 1080, 110, 100, kFrameProducerLive | kFrameBlack);
    if (!run.Pull(frame)) return;
    ExpectNv12Fill(frame, 1920, 1080, 16, 128);
    PublishFrame(h, *mapping, 1920, 1080, 120, 110);
    if (!run.Pull(frame)) return;
    ExpectNv12Fill(frame, 1920, 1080, 120, 110);

    CHECK_HR(run.source->Stop());
    CHECK(NextEvent(*run.stream.Get(), MEStreamStopped));
    CHECK(NextEvent(*run.source.Get(), MESourceStopped));
    CHECK(h.streaming == 0);

    // RGB32 1080p30: a live white frame converts, black is all zero bytes.
    CHECK_HR(run.handler->GetMediaTypeByIndex(1, &type));
    if (!run.StartWith(type.Get())) return;
    CHECK(h.streaming == 1 && h.stream_epoch == 2 && h.active_subtype == kSubtypeRgb32);
    PublishFrame(h, *mapping, 1920, 1080, 235, 128);
    if (!run.Pull(frame)) return;
    CHECK(frame.bytes.size() == 1920u * 1080 * 4);
    if (frame.bytes.size() == 1920u * 1080 * 4) {
        ExpectPixel(frame.bytes.data(), 255, 255, 255, 1);
        ExpectPixel(frame.bytes.data() + frame.bytes.size() - 4, 255, 255, 255, 1);
    }
    PublishFrame(h, *mapping, 1920, 1080, 235, 128, kFrameBlack);
    if (!run.Pull(frame)) return;
    CHECK(frame.bytes.size() == 1920u * 1080 * 4 && AllEqual(frame.bytes.data(), frame.bytes.size(), 0));

    // 4K portrait at 60 fps, selected by the client even though it was never advertised to it.
    CHECK_HR(run.source->Stop());
    CHECK(NextEvent(*run.stream.Get(), MEStreamStopped));
    CHECK(NextEvent(*run.source.Get(), MESourceStopped));
    SetPreferred(h, 2160, 3840, 60, 1);
    CHECK_HR(MakeMediaType({true, 2160, 3840, 60, 1}, &type));
    if (!run.StartWith(type.Get())) return;
    CHECK(h.active_width == 2160 && h.active_height == 3840 && h.active_fps_num == 60);
    PublishFrame(h, *mapping, 2160, 3840, 140, 120);
    if (!run.Pull(frame)) return;
    ExpectNv12Fill(frame, 2160, 3840, 140, 120);
    CHECK(frame.duration == 166666);

    CHECK_HR(run.source->Shutdown());
    CHECK(h.streaming == 0);
    CHECK_HR(run.source->Shutdown());
    ComPtr<IMFPresentationDescriptor> after;
    CHECK(run.source->CreatePresentationDescriptor(&after) == MF_E_SHUTDOWN);
}

// A Session-1 probe source has no mapping: it must still negotiate and stream black.
void TestSourceWithoutMapping() {
    Running run;
    if (!run.Open(nullptr)) return;
    ComPtr<IMFMediaType> type;
    CHECK_HR(run.handler->GetMediaTypeByIndex(0, &type));
    if (!run.StartWith(type.Get())) return;
    Frame frame;
    if (!run.Pull(frame)) return;
    ExpectNv12Fill(frame, 1280, 720, 16, 128);
    CHECK_HR(run.source->Stop());
    CHECK_HR(run.source->Shutdown());
}

// B2: a producer update can land mid-copy, so the reader may write the scratch buffer and still
// reject the frame. That torn data must never be returned, whatever was returned before.
void TestFramePixelsNeverLeaksRejectedFrame() {
    constexpr uint8_t kTorn = 0xA5;
    const MediaMode nv12{true, 1280, 720, 30, 1};
    const MediaMode rgb{false, 1280, 720, 30, 1};
    const size_t nv12_bytes = nv12.SampleBytes();
    const size_t rgb_bytes = rgb.SampleBytes();
    std::vector<uint8_t> black_nv12(nv12_bytes);
    FillBlackNv12(black_nv12.data(), 1280, 720);
    const std::vector<uint8_t> black_rgb(rgb_bytes, 0);

    const auto none = [](uint8_t*) { return false; };
    const auto torn = [&](uint8_t* out) {
        std::memset(out, kTorn, nv12_bytes);
        return false;
    };
    const auto live = [&](uint8_t* out) {  // White: Y=235, UV=128.
        std::memset(out, 235, 1280u * 720u);
        std::memset(out + 1280u * 720u, 128, 1280u * 720u / 2);
        return true;
    };
    const auto is_black_nv12 = [&](const uint8_t* got) { return std::memcmp(got, black_nv12.data(), nv12_bytes) == 0; };
    const auto is_black_rgb = [&](const uint8_t* got) { return std::memcmp(got, black_rgb.data(), rgb_bytes) == 0; };

    FramePixels pixels;
    CHECK(is_black_nv12(pixels.Read(nv12, none)));      // Cached black first.
    CHECK(is_black_nv12(pixels.Read(nv12, torn)));      // The failing interleaving.
    CHECK(is_black_nv12(pixels.Read(nv12, torn)));
    const uint8_t* live_frame = pixels.Read(nv12, live);  // Stable live delivery is untouched.
    CHECK(live_frame[0] == 235 && live_frame[1280 * 720 - 1] == 235 && live_frame[nv12_bytes - 1] == 128);
    CHECK(is_black_nv12(pixels.Read(nv12, torn)));      // After live, a torn read is still black.
    CHECK(is_black_nv12(pixels.Read(nv12, none)));
    live_frame = pixels.Read(nv12, live);
    CHECK(live_frame[0] == 235);

    CHECK(is_black_rgb(pixels.Read(rgb, none)));        // RGB32 fallback is all zero bytes.
    CHECK(is_black_rgb(pixels.Read(rgb, torn)));
    const uint8_t* live_rgb = pixels.Read(rgb, live);   // Converted white.
    ExpectPixel(live_rgb, 255, 255, 255, 1);
    ExpectPixel(live_rgb + rgb_bytes - 4, 255, 255, 255, 1);
    CHECK(is_black_rgb(pixels.Read(rgb, torn)));
    CHECK(is_black_nv12(pixels.Read(nv12, torn)));      // Switching format keeps both clean.

    // An idle stream drops its buffers; black comes straight back, a new mode gets its own size.
    pixels.Release();
    CHECK(is_black_nv12(pixels.Read(nv12, none)));
    CHECK(is_black_nv12(pixels.Read(nv12, torn)));
    pixels.Release();
    CHECK(is_black_rgb(pixels.Read(rgb, torn)));
    const MediaMode hd{true, 1920, 1080, 30, 1};
    const uint8_t* hd_black = pixels.Read(hd, [&](uint8_t* out) {
        std::memset(out, kTorn, hd.SampleBytes());
        return false;
    });
    CHECK(AllEqual(hd_black, 1920u * 1080, 16) && AllEqual(hd_black + 1920u * 1080, 1920u * 1080 / 2, 128));

    // The header-backed overload agrees: a producer that never published yields black.
    FakeMapping mapping;
    InitHeader(mapping.header(), {{1280, 720}, {30, 1}});
    CHECK(is_black_nv12(pixels.Read(mapping.header(), nv12)));
}

using TestFunction = void (*)();

struct TestCase {
    const char* name;
    TestFunction function;
};

}  // namespace

int main() {
    CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    if (FAILED(MFStartup(MF_VERSION))) {
        std::fputs("MFStartup failed\n", stderr);
        return 2;
    }

    const TestCase tests[] = {
        {"GUIDs, constants, offsets", TestGuidsAndConstants},
        {"16-size and rate allowlist", TestAllowlist},
        {"nonce, map name, owner SID, SDDL", TestSecurityValidation},
        {"header init and compatibility", TestHeaderInit},
        {"frame reader", TestReader},
        {"seqlock never returns a torn frame", TestSeqlockNoTornFrames},
        {"preferred mode config seqlock", TestPreferredMode},
        {"hostile header fuzz", TestHostileHeaderFuzz},
        {"NV12 to RGB32 BT.709", TestColorConversion},
        {"sink block", TestSinkBlock},
        {"mapping create, reopen, refuse", TestMapping},
        {"mapping DACL", TestMappingDacl},
        {"activation fails closed, Session-1 deferral", TestActivationFailsClosed},
        {"class factory and ActivateObject", TestClassFactoryAndActivateObject},
        {"IMFMediaTypeHandler media types", TestMediaTypeHandler},
        {"end-to-end streaming", TestStreamingEndToEnd},
        {"source without mapping", TestSourceWithoutMapping},
        {"rejected frame never reaches consumers", TestFramePixelsNeverLeaksRejectedFrame},
    };
    for (const auto& test : tests) {
        const int before = g_failures;
        std::printf("[ RUN  ] %s\n", test.name);
        test.function();
        std::printf("[ %s ] %s\n", g_failures == before ? " OK " : "FAIL", test.name);
    }
    std::printf("%d checks, %d failures\n", g_checks, g_failures);

    MFShutdown();
    CoUninitialize();
    return g_failures == 0 ? 0 : 1;
}
