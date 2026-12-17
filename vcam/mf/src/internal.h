#pragma once

#include "plugcam_mf_abi.h"

#include <mfapi.h>
#include <mferror.h>
#include <mfidl.h>
#include <wrl/client.h>

#include <atomic>
#include <memory>

namespace plugcam_mf {

using Microsoft::WRL::ComPtr;

#define PLUGCAM_RETURN_IF_FAILED(expression) \
    do {                                     \
        const HRESULT plugcam_hr = (expression); \
        if (FAILED(plugcam_hr)) return plugcam_hr; \
    } while (false)

inline std::atomic_ulong module_references{};

// Counts every live COM object so DllCanUnloadNow stays accurate.
class ComLifetime {
public:
    ComLifetime() noexcept { ++module_references; }
    ~ComLifetime() { --module_references; }
    ComLifetime(const ComLifetime&) = delete;
    ComLifetime& operator=(const ComLifetime&) = delete;

    ULONG AddRef() noexcept { return ++references_; }
    ULONG DropRef() noexcept { return --references_; }

private:
    std::atomic_ulong references_{1};
};

struct CloseKernelHandle {
    void operator()(void* handle) const noexcept { CloseHandle(handle); }
};
using KernelHandle = std::unique_ptr<void, CloseKernelHandle>;

constexpr DWORD kStreamId = 0;

}  // namespace plugcam_mf
