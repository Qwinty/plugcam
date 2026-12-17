#pragma once

#include "internal.h"

#include <memory>
#include <string>

namespace plugcam_mf {

// Everything the producer can write is untrusted. These readers validate before they use a value
// and never read outside the fixed slot layout, whatever the header claims.

// The producer's preferred mode, or the 1280x720 @ 30 fallback when the header is null, torn for
// all retries, or outside the allowlist.
PreferredMode ReadPreferredMode(const PlugcamMfHeader* header) noexcept;

// Copies the live frame into nv12 (Nv12Bytes(width, height) bytes) and returns true only when the
// producer published a stable, non-black frame of exactly this size. False means emit black.
bool ReadFrame(const PlugcamMfHeader* header, uint32_t width, uint32_t height,
               uint8_t* nv12) noexcept;

struct SinkMode {
    uint32_t width;
    uint32_t height;
    uint32_t fps_num;
    uint32_t fps_den;
    uint32_t subtype;  // kSubtypeNv12 or kSubtypeRgb32
};

// Tells the producer which mode the consumer negotiated. Returns the new stream epoch, or 0 when
// the sink block could not be claimed.
uint32_t PublishStreamStart(PlugcamMfHeader* header, const SinkMode& mode) noexcept;

// Marks streaming stopped, unless a newer stream has started since `epoch`.
void PublishStreamStop(PlugcamMfHeader* header, uint32_t epoch) noexcept;

// Seeds a freshly created, zeroed section. The magic is written last.
void InitHeader(PlugcamMfHeader* header, const PreferredMode& initial) noexcept;

// The static fields an existing section must carry before the source trusts it.
bool IsCompatibleHeader(const PlugcamMfHeader& header) noexcept;

// The page-file backed section that the app opens by name to feed frames to the Frame Server.
class ShmMapping {
public:
    ~ShmMapping();
    ShmMapping(const ShmMapping&) = delete;
    ShmMapping& operator=(const ShmMapping&) = delete;

    // Creates the section with the protected DACL, or opens one that survived a Frame Server
    // restart. A new section is seeded from `initial`; an existing one must pass
    // IsCompatibleHeader and keeps its producer-written config.
    static HRESULT Open(const wchar_t* name, const std::wstring& sddl,
                        const PreferredMode& initial, std::shared_ptr<ShmMapping>& mapping);

    PlugcamMfHeader* header() const noexcept { return static_cast<PlugcamMfHeader*>(view_); }

private:
    ShmMapping() = default;

    KernelHandle section_;
    void* view_ = nullptr;
};

}  // namespace plugcam_mf
