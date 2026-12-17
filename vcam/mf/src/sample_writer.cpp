#include "sample_writer.h"

#include <mferror.h>
#include <mfapi.h>

#include <cstring>
#include <utility>

namespace plugcam_mf {
namespace {

UINT32 RowBytes(const MediaMode& mode) {
    return mode.nv12 ? mode.width : mode.width * 4;
}

UINT32 FrameRows(const MediaMode& mode) {
    // The tightly packed Y and UV planes have the same row width and the destination has one pitch.
    return mode.nv12 ? mode.height + mode.height / 2 : mode.height;
}

void CopyRows(BYTE* destination, ptrdiff_t pitch, const uint8_t* input, const MediaMode& mode) {
    const auto width = RowBytes(mode);
    const auto rows = FrameRows(mode);
    for (UINT32 row = 0; row < rows; ++row) {
        std::memcpy(destination + row * pitch, input + static_cast<size_t>(row) * width, width);
    }
}

// A flat buffer, so the layout is exactly MF_MT_DEFAULT_STRIDE for every size, including widths a
// 2D buffer would pad (1080, 2160).
HRESULT WriteCpu(const MediaMode& mode, const uint8_t* pixels, IMFSample** result) {
    const auto bytes = static_cast<DWORD>(mode.SampleBytes());
    ComPtr<IMFMediaBuffer> buffer;
    PLUGCAM_RETURN_IF_FAILED(MFCreateAlignedMemoryBuffer(bytes, MF_16_BYTE_ALIGNMENT, &buffer));
    BYTE* data = nullptr;
    PLUGCAM_RETURN_IF_FAILED(buffer->Lock(&data, nullptr, nullptr));
    std::memcpy(data, pixels, bytes);
    PLUGCAM_RETURN_IF_FAILED(buffer->Unlock());
    PLUGCAM_RETURN_IF_FAILED(buffer->SetCurrentLength(bytes));

    ComPtr<IMFSample> sample;
    PLUGCAM_RETURN_IF_FAILED(MFCreateSample(&sample));
    PLUGCAM_RETURN_IF_FAILED(sample->AddBuffer(buffer.Get()));
    return sample.CopyTo(result);
}

// LockDevice blocks until the Frame Server's other D3D11 users release the device.
struct DeviceLock {
    IMFDXGIDeviceManager* manager;
    HANDLE handle;
    bool locked = false;
    ComPtr<ID3D11Device> device;

    HRESULT Lock() {
        const HRESULT hr = manager->LockDevice(handle, IID_PPV_ARGS(&device), TRUE);
        locked = SUCCEEDED(hr);
        return hr;
    }
    HRESULT Unlock() {
        locked = false;
        return manager->UnlockDevice(handle, FALSE);
    }
    ~DeviceLock() {
        if (locked) manager->UnlockDevice(handle, FALSE);
    }
};

}  // namespace

void SampleWriter::DeviceHandle::Reset() {
    if (handle) {
        manager->CloseDeviceHandle(handle);
        handle = nullptr;
    }
    manager.Reset();
}

void SampleWriter::ResetGpu() {
    staging_.Reset();
    allocator_.Reset();
    device_.Reset();
}

HRESULT SampleWriter::InitializeGpu(const MediaMode& mode, IMFMediaType* type,
                                    IMFDXGIDeviceManager* manager) {
    ComPtr<IMFVideoSampleAllocatorEx> allocator;
    PLUGCAM_RETURN_IF_FAILED(MFCreateVideoSampleAllocatorEx(IID_PPV_ARGS(&allocator)));
    PLUGCAM_RETURN_IF_FAILED(allocator->SetDirectXManager(manager));

    ComPtr<IMFAttributes> attributes;
    PLUGCAM_RETURN_IF_FAILED(MFCreateAttributes(&attributes, 3));
    PLUGCAM_RETURN_IF_FAILED(attributes->SetUINT32(MF_SA_D3D11_BINDFLAGS, D3D11_BIND_SHADER_RESOURCE));
    PLUGCAM_RETURN_IF_FAILED(attributes->SetUINT32(MF_SA_D3D11_USAGE, D3D11_USAGE_DEFAULT));
    PLUGCAM_RETURN_IF_FAILED(attributes->SetUINT32(MF_SA_D3D11_SHARED_WITHOUT_MUTEX, TRUE));
    if (FAILED(allocator->InitializeSampleAllocatorEx(4, 8, attributes.Get(), type))) {
        PLUGCAM_RETURN_IF_FAILED(allocator->InitializeSampleAllocatorEx(4, 8, nullptr, type));
    }

    DeviceHandle opened;
    opened.manager = manager;
    PLUGCAM_RETURN_IF_FAILED(manager->OpenDeviceHandle(&opened.handle));
    DeviceLock lock{manager, opened.handle, false, {}};
    PLUGCAM_RETURN_IF_FAILED(lock.Lock());

    D3D11_TEXTURE2D_DESC desc{};
    desc.Width = mode.width;
    desc.Height = mode.height;
    desc.MipLevels = 1;
    desc.ArraySize = 1;
    desc.Format = mode.nv12 ? DXGI_FORMAT_NV12 : DXGI_FORMAT_B8G8R8X8_UNORM;
    desc.SampleDesc.Count = 1;
    desc.Usage = D3D11_USAGE_STAGING;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
    const HRESULT create_hr = lock.device->CreateTexture2D(&desc, nullptr, &staging_);
    const HRESULT unlock_hr = lock.Unlock();
    PLUGCAM_RETURN_IF_FAILED(create_hr);
    PLUGCAM_RETURN_IF_FAILED(unlock_hr);

    device_.manager = std::move(opened.manager);
    device_.handle = std::exchange(opened.handle, nullptr);
    allocator_ = std::move(allocator);
    return S_OK;
}

HRESULT SampleWriter::WriteGpu(const MediaMode& mode, const uint8_t* pixels, IMFSample** result) {
    ComPtr<IMFSample> sample;
    PLUGCAM_RETURN_IF_FAILED(allocator_->AllocateSample(&sample));
    ComPtr<IMFMediaBuffer> buffer;
    PLUGCAM_RETURN_IF_FAILED(sample->GetBufferByIndex(0, &buffer));
    ComPtr<IMFDXGIBuffer> dxgi;
    PLUGCAM_RETURN_IF_FAILED(buffer.As(&dxgi));
    ComPtr<ID3D11Texture2D> target;
    PLUGCAM_RETURN_IF_FAILED(dxgi->GetResource(IID_PPV_ARGS(&target)));
    UINT subresource = 0;
    PLUGCAM_RETURN_IF_FAILED(dxgi->GetSubresourceIndex(&subresource));

    DeviceLock lock{device_.manager.Get(), device_.handle, false, {}};
    PLUGCAM_RETURN_IF_FAILED(lock.Lock());
    ComPtr<ID3D11DeviceContext> context;
    lock.device->GetImmediateContext(&context);

    D3D11_TEXTURE2D_DESC destination{};
    D3D11_TEXTURE2D_DESC source{};
    target->GetDesc(&destination);
    staging_->GetDesc(&source);
    if (destination.Width != source.Width || destination.Height != source.Height ||
        destination.Format != source.Format) {
        return MF_E_INVALIDMEDIATYPE;
    }

    D3D11_MAPPED_SUBRESOURCE mapped{};
    PLUGCAM_RETURN_IF_FAILED(context->Map(staging_.Get(), 0, D3D11_MAP_WRITE, 0, &mapped));
    CopyRows(static_cast<BYTE*>(mapped.pData), mapped.RowPitch, pixels, mode);
    context->Unmap(staging_.Get(), 0);
    context->CopySubresourceRegion(target.Get(), subresource, 0, 0, 0, staging_.Get(), 0, nullptr);
    context->Flush();
    const HRESULT removed_hr = lock.device->GetDeviceRemovedReason();
    const HRESULT unlock_hr = lock.Unlock();
    PLUGCAM_RETURN_IF_FAILED(removed_hr);
    PLUGCAM_RETURN_IF_FAILED(unlock_hr);
    return sample.CopyTo(result);
}

HRESULT SampleWriter::Write(const MediaMode& mode, IMFMediaType* type, IMFDXGIDeviceManager* manager,
                            uint64_t configuration, const uint8_t* pixels, IMFSample** sample) {
    if (configuration_ != configuration) {
        ResetGpu();
        configuration_ = configuration;
        if (manager && FAILED(InitializeGpu(mode, type, manager))) ResetGpu();
    }
    if (allocator_ && SUCCEEDED(WriteGpu(mode, pixels, sample))) return S_OK;
    return WriteCpu(mode, pixels, sample);
}

}  // namespace plugcam_mf
