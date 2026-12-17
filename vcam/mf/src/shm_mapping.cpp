#include "shm.h"

#include <sddl.h>

#include <cstring>

namespace plugcam_mf {
namespace {

struct UnmapDeleter {
    void operator()(void* view) const noexcept { UnmapViewOfFile(view); }
};

constexpr int kMaxClaimSpins = 1000;

// A producer with write access can leave sink_seq odd. Give up instead of spinning on it.
bool ClaimSink(PlugcamMfHeader& header) noexcept {
    for (int spin = 0; spin < kMaxClaimSpins; ++spin) {
        const LONG seq = header.sink_seq;
        if ((seq & 1) == 0 &&
            InterlockedCompareExchange(&header.sink_seq, static_cast<LONG>(static_cast<ULONG>(seq) + 1u),
                                       seq) == seq) {
            return true;
        }
        YieldProcessor();
    }
    return false;
}

void ReleaseSink(PlugcamMfHeader& header) noexcept {
    MemoryBarrier();
    InterlockedIncrement(&header.sink_seq);
}

}  // namespace

uint32_t PublishStreamStart(PlugcamMfHeader* header, const SinkMode& mode) noexcept {
    if (!header || !ClaimSink(*header)) return 0;
    const uint32_t epoch = header->stream_epoch + 1;
    header->active_width = mode.width;
    header->active_height = mode.height;
    header->active_fps_num = mode.fps_num;
    header->active_fps_den = mode.fps_den;
    header->active_subtype = mode.subtype;
    header->stream_epoch = epoch;
    header->streaming = 1;
    ReleaseSink(*header);
    return epoch;
}

void PublishStreamStop(PlugcamMfHeader* header, uint32_t epoch) noexcept {
    if (!header || epoch == 0 || !ClaimSink(*header)) return;
    if (header->stream_epoch == epoch) header->streaming = 0;
    ReleaseSink(*header);
}

void InitHeader(PlugcamMfHeader* header, const PreferredMode& initial) noexcept {
    header->abi_version = kAbiVersion;
    header->header_bytes = kHeaderBytes;
    header->mapping_size = kMappingSize;
    header->slot_capacity = kSlotCapacity;
    header->max_width = kMaxWidth;
    header->max_height = kMaxHeight;
    header->format_code = kFormatNv12;
    header->frame_flags = kFrameBlack;
    header->slot0_offset = kSlot0Offset;
    header->slot1_offset = kSlot1Offset;
    header->preferred_width = initial.size.width;
    header->preferred_height = initial.size.height;
    header->preferred_fps_num = initial.rate.num;
    header->preferred_fps_den = initial.rate.den;
    header->streaming = 0;
    MemoryBarrier();
    std::memcpy(header->magic, kMagic, sizeof(kMagic));
}

bool IsCompatibleHeader(const PlugcamMfHeader& header) noexcept {
    return std::memcmp(header.magic, kMagic, sizeof(kMagic)) == 0 && header.abi_version == kAbiVersion &&
           header.header_bytes == kHeaderBytes && header.mapping_size == kMappingSize &&
           header.slot_capacity == kSlotCapacity && header.slot0_offset == kSlot0Offset &&
           header.slot1_offset == kSlot1Offset;
}

ShmMapping::~ShmMapping() {
    if (view_) UnmapViewOfFile(view_);
}

HRESULT ShmMapping::Open(const wchar_t* name, const std::wstring& sddl, const PreferredMode& initial,
                         std::shared_ptr<ShmMapping>& mapping) {
    PSECURITY_DESCRIPTOR raw_descriptor = nullptr;
    if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.c_str(), SDDL_REVISION_1,
                                                              &raw_descriptor, nullptr)) {
        return HRESULT_FROM_WIN32(GetLastError());
    }
    const std::unique_ptr<void, decltype(&LocalFree)> descriptor(raw_descriptor, LocalFree);
    SECURITY_ATTRIBUTES security{sizeof(security), descriptor.get(), FALSE};

    // SEC_COMMIT on the page file leaves the pages demand-zero, so an idle camera costs one page.
    SetLastError(ERROR_SUCCESS);
    const HANDLE section = CreateFileMappingW(INVALID_HANDLE_VALUE, &security,
                                              PAGE_READWRITE | SEC_COMMIT, 0, kMappingSize, name);
    if (!section) return HRESULT_FROM_WIN32(GetLastError());
    const bool existed = GetLastError() == ERROR_ALREADY_EXISTS;

    std::shared_ptr<ShmMapping> opened(new ShmMapping);
    opened->section_.reset(section);
    opened->view_ = MapViewOfFile(section, FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, kMappingSize);
    if (!opened->view_) return HRESULT_FROM_WIN32(GetLastError());

    PlugcamMfHeader* header = opened->header();
    if (existed) {
        if (!IsCompatibleHeader(*header)) return HRESULT_FROM_WIN32(ERROR_INVALID_DATA);
    } else {
        InitHeader(header, initial);
    }
    mapping = std::move(opened);
    return S_OK;
}

}  // namespace plugcam_mf
