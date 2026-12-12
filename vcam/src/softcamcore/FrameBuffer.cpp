#include "FrameBuffer.h"

#include <windows.h>
#include <mutex> // lock_guard
#include <algorithm>
#include <cmath>


namespace softcam {


const char NamedMutexName[] = "Plugcam Camera/NamedMutex";
const char SharedMemoryName[] = "Plugcam Camera/SharedMemory";
const char* const FrameEventNames[] = {
    "Plugcam Camera/FrameEvent0",
    "Plugcam Camera/FrameEvent1",
};
const uint8_t ProtocolVersion = 2;
constexpr uint32_t FEATURE_FRAME_EVENTS = 1u;


struct FrameBuffer::Header
{
    uint32_t    m_image_offset;
    uint16_t    m_width;
    uint16_t    m_height;
    float       m_framerate;
    uint8_t     m_is_active;
    uint8_t     m_connected_min_version; // 0 or 1 or 2
    uint8_t     m_watchdog_sender_heartbeat;
    uint8_t     m_watchdog_receiver_heartbeat;
    uint64_t    m_frame_counter;
    uint32_t    m_features;
    uint32_t    m_reserved;

    uint8_t*    imageData();
};

struct FrameBuffer::FrameEvents
{
    HANDLE e[2] = { nullptr, nullptr };

    static std::shared_ptr<FrameEvents> connect(bool sender)
    {
        auto events = std::make_shared<FrameEvents>();
        for (int i = 0; i < 2; ++i)
        {
            const auto name = FrameEventNames[i];
            auto& handle = events->e[i];
            handle = sender
                ? CreateEventA(nullptr, TRUE, FALSE, name)
                : OpenEventA(SYNCHRONIZE, FALSE, name);
            if (!handle ||
                (sender && GetLastError() == ERROR_ALREADY_EXISTS && !ResetEvent(handle)))
            {
                return {};
            }
        }
        return events;
    }

    ~FrameEvents()
    {
        for (auto handle : e)
        {
            if (handle) CloseHandle(handle);
        }
    }
};


uint8_t* FrameBuffer::Header::imageData()
{
    uint8_t *image = reinterpret_cast<uint8_t*>(this) + m_image_offset;
    return image;
}


FrameBuffer FrameBuffer::create(
                        int             width,
                        int             height,
                        float           framerate)
{
    FrameBuffer fb(NamedMutexName);

    if (!checkDimensions(width, height))
    {
        return fb;
    }
    if (framerate < 0.0f)
    {
        return fb;
    }

    auto shmem_size = calcMemorySize((uint16_t)width, (uint16_t)height);
    fb.m_shmem = SharedMemory::create(SharedMemoryName, shmem_size);
    if (fb.m_shmem)
    {
        std::lock_guard<NamedMutex> lock(fb.m_mutex);

        fb.m_events = FrameEvents::connect(true);
        auto frame = fb.header();
        frame->m_image_offset = sizeof(Header);
        frame->m_width = (uint16_t)width;
        frame->m_height = (uint16_t)height;
        frame->m_framerate = framerate;
        frame->m_is_active = 1;
        frame->m_connected_min_version = 0;
        frame->m_watchdog_sender_heartbeat = 0;
        frame->m_watchdog_receiver_heartbeat = 0;
        frame->m_frame_counter = 0;
        frame->m_features = fb.m_events ? FEATURE_FRAME_EVENTS : 0;
        frame->m_reserved = 0;

        auto mutex = fb.m_mutex;
        fb.m_sender_watchdog = Watchdog::createHeartbeat(
            WATCHDOG_HEARTBEAT_INTERVAL,
            [mutex, frame]() mutable
            {
                std::lock_guard<NamedMutex> lock(mutex);
                frame->m_watchdog_sender_heartbeat += 1;
            });
        fb.m_receiver_watchdog = Watchdog::createMonitor(
            WATCHDOG_MONITOR_INTERVAL,
            WATCHDOG_TIMEOUT,
            [mutex, frame]() mutable
            {
                std::lock_guard<NamedMutex> lock(mutex);
                return frame->m_watchdog_receiver_heartbeat;
            });
    }
    return fb;
}

FrameBuffer FrameBuffer::empty()
{
    return FrameBuffer(NamedMutexName);
}

bool FrameBuffer::peek(
                    int*            out_width,
                    int*            out_height,
                    float*          out_framerate,
                    bool*           out_active)
{
    auto shmem = SharedMemory::open(SharedMemoryName);
    if (!shmem)
    {
        return false;
    }
    NamedMutex mutex(NamedMutexName);
    std::lock_guard<NamedMutex> lock(mutex);

    auto frame = validHeader(shmem);
    if (!frame)
    {
        return false;
    }
    if (out_width) *out_width = frame->m_width;
    if (out_height) *out_height = frame->m_height;
    if (out_framerate) *out_framerate = frame->m_framerate;
    if (out_active) *out_active = frame->m_is_active != 0;
    return true;
}

FrameBuffer FrameBuffer::open()
{
    return openImpl(false, 0, 0);
}

FrameBuffer FrameBuffer::openMatching(
                    int             expected_width,
                    int             expected_height)
{
    return openImpl(true, expected_width, expected_height);
}

FrameBuffer FrameBuffer::openImpl(
                    bool            require_match,
                    int             expected_width,
                    int             expected_height)
{
    FrameBuffer fb(NamedMutexName);

    fb.m_shmem = SharedMemory::open(SharedMemoryName);
    if (fb.m_shmem)
    {
        std::lock_guard<NamedMutex> lock(fb.m_mutex);

        auto valid = validHeader(fb.m_shmem);
        if (!valid ||
            (require_match &&
             (!valid->m_is_active ||
              valid->m_width != expected_width ||
              valid->m_height != expected_height)))
        {
            fb.m_shmem = {};
            return fb;
        }
        auto frame = fb.header();
        const auto features = frame->m_image_offset >= sizeof(Header) ? frame->m_features : 0;
        if (features & FEATURE_FRAME_EVENTS)
        {
            fb.m_events = FrameEvents::connect(false);
        }

        auto mutex = fb.m_mutex;
        fb.m_sender_watchdog = Watchdog::createMonitor(
            WATCHDOG_MONITOR_INTERVAL,
            WATCHDOG_TIMEOUT,
            [mutex, frame]() mutable
            {
                std::lock_guard<NamedMutex> lock(mutex);
                return frame->m_watchdog_sender_heartbeat;
            });
        fb.m_receiver_watchdog = Watchdog::createHeartbeat(
            WATCHDOG_HEARTBEAT_INTERVAL,
            [mutex, frame]() mutable
            {
                std::lock_guard<NamedMutex> lock(mutex);
                frame->m_watchdog_receiver_heartbeat += 1;
            });
        if (0 == frame->m_connected_min_version ||
            ProtocolVersion <= frame->m_connected_min_version)
        {
            frame->m_connected_min_version = ProtocolVersion;
        }
        frame->m_watchdog_receiver_heartbeat += 1;
    }

    return fb;
}

FrameBuffer&
FrameBuffer::operator =(const FrameBuffer& fb)
{
    m_receiver_watchdog = {};
    m_sender_watchdog = {};
    m_shmem = {};
    m_shmem = fb.m_shmem;
    m_sender_watchdog = fb.m_sender_watchdog;
    m_receiver_watchdog = fb.m_receiver_watchdog;
    m_events = fb.m_events;
    return *this;
}

void* FrameBuffer::handle() const
{
    return const_cast<void*>(m_shmem.get());
}

int FrameBuffer::width() const
{
    std::lock_guard<NamedMutex> lock(m_mutex);
    return m_shmem ? header()->m_width : 0;
}

int FrameBuffer::height() const
{
    std::lock_guard<NamedMutex> lock(m_mutex);
    return m_shmem ? header()->m_height : 0;
}

float FrameBuffer::framerate() const
{
    std::lock_guard<NamedMutex> lock(m_mutex);
    return m_shmem ? header()->m_framerate : 0.0f;
}

uint64_t FrameBuffer::frameCounter() const
{
    std::lock_guard<NamedMutex> lock(m_mutex);
    return m_shmem ? header()->m_frame_counter : 0;
}

bool FrameBuffer::active() const
{
    std::lock_guard<NamedMutex> lock(m_mutex);
    return m_shmem && header()->m_is_active;
}

bool FrameBuffer::connected() const
{
    std::lock_guard<NamedMutex> lock(m_mutex);
    if (m_shmem)
    {
        auto ver = header()->m_connected_min_version;
        if (0 == ver)
        {
            // No receivers connected
            return false;
        }
        if (1 == ver)
        {
            // At least one of the connected receivers is version 1.
            // Since receivers of version 1 don't have receiver-watchdog,
            // we won't know their disconnection.
            return true;
        }
        return m_receiver_watchdog.alive();
    }
    return false;
}

void FrameBuffer::deactivate()
{
    if (!m_shmem) return;
    {
        std::lock_guard<NamedMutex> lock(m_mutex);
        header()->m_is_active = 0;
    }
    if (m_events)
    {
        SetEvent(m_events->e[0]);
        SetEvent(m_events->e[1]);
    }
}

void FrameBuffer::write(const void* image_bits)
{
    if (!m_shmem) return;
    uint64_t next;
    {
        std::lock_guard<NamedMutex> lock(m_mutex);
        auto frame = header();
        std::memcpy(
                frame->imageData(),
                image_bits,
                (std::size_t)3 * frame->m_width * frame->m_height);
        next = frame->m_frame_counter + 1;
        // A reader that sees this counter must find the following event reset.
        if (m_events) ResetEvent(m_events->e[(next + 1) & 1]);
        frame->m_frame_counter = next;
    }
    if (m_events) SetEvent(m_events->e[next & 1]);
}

void FrameBuffer::transferToDIB(void* image_bits, uint64_t* out_frame_counter)
{
    if (!m_shmem)
    {
        *out_frame_counter = 0;
        return;
    }
    std::lock_guard<NamedMutex> lock(m_mutex);

    auto frame = header();
    {
        int w = frame->m_width;
        int h = frame->m_height;
        int gap = ((w * 3 + 3) & ~3) - w * 3;
        const std::uint8_t* image = frame->imageData();
        std::uint8_t* dest = (std::uint8_t*)image_bits;
        for (int y = 0; y < h; y++)
        {
            const std::uint8_t* src = image + 3 * w * (h - 1 - y);
            std::memcpy(dest, src, 3 * (uint32_t)w);
            dest += 3 * w + gap;
        }
        *out_frame_counter = frame->m_frame_counter;
    }
}

bool FrameBuffer::waitForNewFrame(uint64_t frame_counter, float time_out)
{
    if (!m_shmem) return false;
    Timer timer;
    for (;;)
    {
        uint64_t current;
        bool active;
        {
            std::lock_guard<NamedMutex> lock(m_mutex);
            const auto frame = header();
            current = frame->m_frame_counter;
            active = frame->m_is_active != 0;
        }
        if (!active || !m_sender_watchdog.alive()) return false;
        if (current != frame_counter) return true;
        const float remaining = time_out - timer.get();
        if (time_out > 0.0f && remaining <= 0.0f) return true;

        if (m_events)
        {
            // Bound the wait so sender-watchdog expiry is observed even if the sender died.
            const float slice = time_out > 0.0f ? (std::min)(remaining, 0.1f) : 0.1f;
            WaitForSingleObject(m_events->e[(current + 1) & 1],
                                static_cast<DWORD>(std::ceil(slice * 1000.0f)));
        }
        else
        {
            Timer::sleep(0.001f);
        }
    }
}

void FrameBuffer::release()
{
    m_receiver_watchdog.stop();
    m_sender_watchdog.stop();
    m_shmem = SharedMemory{};
    m_events.reset();
}

FrameBuffer::Header* FrameBuffer::header()
{
    return static_cast<Header*>(m_shmem.get());
}

const FrameBuffer::Header* FrameBuffer::header() const
{
    return static_cast<const Header*>(m_shmem.get());
}

const FrameBuffer::Header* FrameBuffer::validHeader(const SharedMemory& shmem)
{
    static_assert(sizeof(Header) == 32, "Header size must be 32 bytes");
    static_assert(offsetof(Header, m_frame_counter) == 16, "m_frame_counter offset must be 16");
    static_assert(offsetof(Header, m_features) == 24, "m_features offset must be 24");

    constexpr auto legacy_size = offsetof(Header, m_features);
    auto size = shmem.size();
    if (size < legacy_size)
    {
        return nullptr;
    }
    auto frame = static_cast<const Header*>(shmem.get());
    if (!checkDimensions(frame->m_width, frame->m_height) ||
        frame->m_framerate < 0.0f)
    {
        return nullptr;
    }
    uint32_t image_size = (uint32_t)frame->m_width * (uint32_t)frame->m_height * 3;
    if (frame->m_image_offset < legacy_size || size <= frame->m_image_offset ||
        size - frame->m_image_offset < image_size)
    {
        return nullptr;
    }
    return frame;
}

bool FrameBuffer::checkDimensions(
                        int width,
                        int height)
{
    // We reject big numbers and numbers not multiple of four.
    // Too large pictures may exceed the 32-bit limit of DIBitmap and shared memory.
    // Sizes which are not multiple of four tend to cause problems in the subsequent
    // processes such as color conversion or compression in video applications.
    if (width < 1 || width > 16384 || width % 4 != 0 ||
        height < 1 || height > 16384 || height % 4 != 0)
    {
        return false;
    }
    return true;
}

uint32_t FrameBuffer::calcMemorySize(
                        uint16_t width,
                        uint16_t height)
{
    uint32_t header_size = sizeof(Header);
    uint32_t image_size = (uint32_t)width * height * 3;
    uint32_t shmem_size = header_size + image_size;
    return shmem_size;
}


} //namespace softcam
