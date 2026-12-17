#pragma once

#include "media_types.h"

#include <d3d11.h>

namespace plugcam_mf {

// Wraps tightly packed pixels into an IMFSample: a D3D11 texture when the Frame Server supplied a
// device manager (what Teams and Windows Camera use), otherwise, or when the GPU path fails, a
// system-memory 2D buffer. Owned and used by one stream worker thread.
class SampleWriter {
public:
    // `configuration` changes whenever the mode or the device manager does, which rebuilds the
    // GPU resources.
    HRESULT Write(const MediaMode& mode, IMFMediaType* type, IMFDXGIDeviceManager* manager,
                  uint64_t configuration, const uint8_t* pixels, IMFSample** sample);

    // Drops the GPU resources so an idle camera holds no textures.
    void Reset() {
        ResetGpu();
        configuration_ = 0;
    }

private:
    HRESULT InitializeGpu(const MediaMode& mode, IMFMediaType* type, IMFDXGIDeviceManager* manager);
    HRESULT WriteGpu(const MediaMode& mode, const uint8_t* pixels, IMFSample** sample);
    void ResetGpu();

    struct DeviceHandle {
        ComPtr<IMFDXGIDeviceManager> manager;
        HANDLE handle = nullptr;
        ~DeviceHandle() { Reset(); }
        void Reset();
    };

    DeviceHandle device_;
    ComPtr<IMFVideoSampleAllocatorEx> allocator_;
    ComPtr<ID3D11Texture2D> staging_;
    uint64_t configuration_ = 0;
};

}  // namespace plugcam_mf
