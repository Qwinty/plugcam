#include <softcamcore/FrameBuffer.h>
#include <gtest/gtest.h>

#include <windows.h>
#include <array>
#include <chrono>
#include <cstring>
#include <future>
#include <mutex>
#include <vector>
#include <atomic>
#include <thread>


namespace FrameBufferTest {
namespace sc = softcam;

constexpr float WATCHDOG_DETECTION_WAIT =
    sc::FrameBuffer::WATCHDOG_TIMEOUT + 2 * sc::FrameBuffer::WATCHDOG_MONITOR_INTERVAL + 0.1f;

using Clock = std::chrono::steady_clock;
using Milliseconds = std::chrono::duration<double, std::milli>;
using namespace std::chrono_literals;

constexpr char SharedMemoryName[] = "Plugcam Camera/SharedMemory";
constexpr char NamedMutexName[] = "Plugcam Camera/NamedMutex";
constexpr char FrameEvent0Name[] = "Plugcam Camera/FrameEvent0";
using TestImage = std::array<uint8_t, 4 * 4 * 3>;

struct LegacyHeader
{
    uint32_t image_offset;
    uint16_t width;
    uint16_t height;
    float framerate;
    uint8_t active;
    uint8_t connected_min_version;
    uint8_t sender_heartbeat;
    uint8_t receiver_heartbeat;
    uint64_t frame_counter;
};

static_assert(sizeof(LegacyHeader) == 24, "Legacy header size");
static_assert(offsetof(LegacyHeader, frame_counter) == 16, "Legacy frame counter offset");

TEST(FrameBuffer, Basic1) {
    auto fb = sc::FrameBuffer::create(320, 240, 60);

    EXPECT_TRUE( fb );
    EXPECT_NE( fb.handle(), nullptr );
    EXPECT_EQ( fb.width(), 320 );
    EXPECT_EQ( fb.height(), 240 );
    EXPECT_EQ( fb.framerate(), 60.0f );
    EXPECT_EQ( fb.active(), true );
    EXPECT_EQ( fb.connected(), false );
}

TEST(FrameBuffer, Basic2) {
    auto sender = sc::FrameBuffer::create(320, 240, 60);
    auto receiver = sc::FrameBuffer::open();

    EXPECT_TRUE( sender );
    EXPECT_TRUE( receiver );
    EXPECT_NE( sender.handle(), nullptr );
    EXPECT_NE( receiver.handle(), nullptr );
    EXPECT_NE( sender.handle(), receiver.handle() );
    EXPECT_EQ( sender.width(), 320 );
    EXPECT_EQ( sender.height(), 240 );
    EXPECT_EQ( sender.framerate(), 60.0f );
    EXPECT_EQ( sender.active(), true );
    EXPECT_EQ( sender.connected(), true );
    EXPECT_EQ( receiver.width(), 320 );
    EXPECT_EQ( receiver.height(), 240 );
    EXPECT_EQ( receiver.framerate(), 60.0f );
    EXPECT_EQ( receiver.active(), true );
    EXPECT_EQ( receiver.connected(), true );
}

TEST(FrameBuffer, FramerateIsOptional) {
    auto fb = sc::FrameBuffer::create(320, 240);

    EXPECT_TRUE( fb );
    EXPECT_NE( fb.handle(), nullptr );
    EXPECT_EQ( fb.framerate(), 0.0f );
}

TEST(FrameBuffer, InvalidArgs) {
    {
        auto fb = sc::FrameBuffer::create(0, 240);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
        EXPECT_EQ( fb.width(), 0 );
        EXPECT_EQ( fb.height(), 0 );
        EXPECT_EQ( fb.framerate(), 0.0f );
        EXPECT_EQ( fb.active(), false );
    }{
        auto fb = sc::FrameBuffer::create(320, 0);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }{
        auto fb = sc::FrameBuffer::create(0, 0);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }{
        auto fb = sc::FrameBuffer::create(-320, 240);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }{
        auto fb = sc::FrameBuffer::create(320, -240);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }{
        auto fb = sc::FrameBuffer::create(320, 240, -60);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }
}

TEST(FrameBuffer, TooLarge) {
    {
        auto fb = sc::FrameBuffer::create(32000, 240);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }{
        auto fb = sc::FrameBuffer::create(320, 24000);
        EXPECT_FALSE( fb );
        EXPECT_EQ( fb.handle(), nullptr );
    }
}

TEST(FrameBuffer, OpenBeforeCreateFails) {
    auto receiver = sc::FrameBuffer::open();
    auto sender = sc::FrameBuffer::create(320, 240);

    EXPECT_FALSE( receiver );
    EXPECT_TRUE( sender );
    EXPECT_EQ( receiver.handle(), nullptr );
    EXPECT_NE( sender.handle(), nullptr );
    EXPECT_EQ( sender.connected(), false );
}

TEST(FrameBuffer, MultipleCreateFails) {
    auto fb1 = sc::FrameBuffer::create(320, 240, 60);
    auto fb2 = sc::FrameBuffer::create(320, 240, 60);

    EXPECT_TRUE( fb1 );
    EXPECT_FALSE( fb2 );
    EXPECT_NE( fb1.handle(), nullptr );
    EXPECT_EQ( fb2.handle(), nullptr );
}

TEST(FrameBuffer, MultipleOpenSucceeds) {
    auto sender = sc::FrameBuffer::create(320, 240, 60);
    auto receiver1 = sc::FrameBuffer::open();
    auto receiver2 = sc::FrameBuffer::open();

    EXPECT_TRUE( sender );
    EXPECT_TRUE( receiver1 );
    EXPECT_TRUE( receiver2 );
    EXPECT_NE( sender.handle(), nullptr );
    EXPECT_NE( receiver1.handle(), nullptr );
    EXPECT_NE( receiver2.handle(), nullptr );
    EXPECT_NE( sender.handle(), receiver1.handle() );
    EXPECT_NE( sender.handle(), receiver2.handle() );
    EXPECT_NE( receiver1.handle(), receiver2.handle() );
    EXPECT_EQ( sender.connected(), true );
}

TEST(FrameBuffer, CanCopyAssign)
{
    {
        auto fb1 = sc::FrameBuffer::create(320, 240, 60);
        EXPECT_NO_THROW({
            auto fb2 = fb1;
        });
    }
    {
        auto fb1 = sc::FrameBuffer::create(320, 240, 60);
        EXPECT_NO_THROW({
            fb1 = sc::FrameBuffer::create(320, 240, 60);
        });
    }
    {
        auto fb1 = sc::FrameBuffer::create(320, 240, 60);
        auto fb2 = sc::FrameBuffer::open();
        EXPECT_NO_THROW({
            fb2 = sc::FrameBuffer::open();
        });
    }
    {
        auto sender = sc::FrameBuffer::create(4, 4);
        auto receiver = sc::FrameBuffer::open();
        ASSERT_TRUE(sender);
        ASSERT_TRUE(receiver);
        auto copy = sc::FrameBuffer::empty();
        copy = receiver;
        receiver.release();

        std::promise<void> ready;
        auto waiting = ready.get_future();
        auto woke = std::async(std::launch::async, [&] {
            ready.set_value();
            return copy.waitForNewFrame(0, 0.5f);
        });
        waiting.get();
        EXPECT_EQ(woke.wait_for(10ms), std::future_status::timeout);
        sender.write(TestImage{}.data());
        EXPECT_EQ(woke.wait_for(50ms), std::future_status::ready);
        EXPECT_TRUE(woke.get());
        sender.release();

        // The assigned receiver is the only remaining owner of the event handles.
        auto event = OpenEventA(SYNCHRONIZE, FALSE, FrameEvent0Name);
        ASSERT_NE(event, nullptr);
        CloseHandle(event);
    }
}

TEST(FrameBuffer, TwoReadersWakeOnEveryFrame) {
    constexpr uint64_t frame_count = 200;
    auto sender = sc::FrameBuffer::create(4, 4);
    ASSERT_TRUE(sender);

    struct ReaderResult
    {
        uint64_t distinct = 0;
        Clock::duration longest_wait{};
    };
    auto read = [frame_count](std::promise<void>& ready) {
        auto receiver = sc::FrameBuffer::open();
        ready.set_value();
        ReaderResult result;
        TestImage image{};
        uint64_t current = 0;
        while (current < frame_count) {
            const auto before = Clock::now();
            const auto previous = current;
            if (!receiver.waitForNewFrame(previous, 2.0f)) break;
            const auto elapsed = Clock::now() - before;
            if (elapsed > result.longest_wait) result.longest_wait = elapsed;
            receiver.transferToDIB(image.data(), &current);
            if (current == previous) break;
            ++result.distinct;
        }
        return result;
    };

    std::promise<void> ready1, ready2;
    auto waiting1 = ready1.get_future();
    auto waiting2 = ready2.get_future();
    auto reader1 = std::async(std::launch::async, read, std::ref(ready1));
    auto reader2 = std::async(std::launch::async, read, std::ref(ready2));
    waiting1.get();
    waiting2.get();

    const TestImage image{};
    for (uint64_t i = 0; i < frame_count; ++i) {
        sc::Timer::sleep(0.005f);
        sender.write(image.data());
    }

    for (const auto& result : {reader1.get(), reader2.get()}) {
        EXPECT_GE(result.distinct, 190u);
        EXPECT_LT(Milliseconds(result.longest_wait).count(), 100.0);
    }
}

TEST(FrameBuffer, NoSpinWhileIdle) {
    auto sender = sc::FrameBuffer::create(4, 4);
    auto receiver = sc::FrameBuffer::open();
    ASSERT_TRUE(sender);
    ASSERT_TRUE(receiver);
    sender.write(TestImage{}.data());

    ULONG64 before = 0, after = 0;
    ASSERT_TRUE(QueryThreadCycleTime(GetCurrentThread(), &before));
    const auto started = Clock::now();
    const bool ready = receiver.waitForNewFrame(1, 0.5f);
    const auto elapsed = Clock::now() - started;
    ASSERT_TRUE(QueryThreadCycleTime(GetCurrentThread(), &after));

    EXPECT_TRUE(ready);
    EXPECT_GE(std::chrono::duration_cast<std::chrono::milliseconds>(elapsed).count(), 499);
    EXPECT_LT(after - before, 5'000'000u);
}

TEST(FrameBuffer, DeactivateWakesAllReadersFast) {
    auto sender = sc::FrameBuffer::create(4, 4);
    ASSERT_TRUE(sender);
    auto read = [](std::promise<void>& ready) {
        auto receiver = sc::FrameBuffer::open();
        ready.set_value();
        EXPECT_TRUE(receiver);
        const auto active = receiver.waitForNewFrame(0, 2.0f);
        return std::make_pair(active, Clock::now());
    };
    std::promise<void> ready1, ready2;
    auto waiting1 = ready1.get_future();
    auto waiting2 = ready2.get_future();
    auto reader1 = std::async(std::launch::async, read, std::ref(ready1));
    auto reader2 = std::async(std::launch::async, read, std::ref(ready2));
    waiting1.get();
    waiting2.get();
    sc::Timer::sleep(0.01f);

    const auto stopped = Clock::now();
    sender.deactivate();

    for (const auto& result : {reader1.get(), reader2.get()}) {
        EXPECT_FALSE(result.first);
        EXPECT_GE(result.second, stopped);
        EXPECT_LT(Milliseconds(result.second - stopped).count(), 20.0);
    }
}

TEST(FrameBuffer, LegacySenderFallsBackToPolling) {
    auto shmem = sc::SharedMemory::create(SharedMemoryName, sizeof(LegacyHeader) + sizeof(TestImage));
    ASSERT_TRUE(shmem);
    sc::NamedMutex mutex(NamedMutexName);
    auto* header = static_cast<LegacyHeader*>(shmem.get());
    {
        const std::lock_guard<sc::NamedMutex> lock(mutex);
        *header = {sizeof(LegacyHeader), 4, 4, 0.0f, 1, 0, 0, 0, 0};
    }
    auto receiver = sc::FrameBuffer::open();
    ASSERT_TRUE(receiver);

    std::array<Clock::time_point, 12> written{};
    std::thread sender([&] {
        for (auto& time : written) {
            sc::Timer::sleep(0.01f);
            const std::lock_guard<sc::NamedMutex> lock(mutex);
            time = Clock::now();
            ++header->frame_counter;
        }
        sc::Timer::sleep(0.01f);
        const std::lock_guard<sc::NamedMutex> lock(mutex);
        header->active = 0;
    });

    uint64_t current = 0;
    TestImage image{};
    for (size_t i = 0; i < written.size(); ++i) {
        if (!receiver.waitForNewFrame(current, 0.5f)) break;
        receiver.transferToDIB(image.data(), &current);
        EXPECT_EQ(current, i + 1);
        if (current != i + 1) break;
        EXPECT_LE(Milliseconds(Clock::now() - written[i]).count(), 3.0);
    }
    EXPECT_EQ(current, written.size());
    EXPECT_FALSE(receiver.waitForNewFrame(current, 0.5f));
    sender.join();
}

TEST(FrameBuffer, NewSenderReadableByLegacyLayout) {
    auto sender = sc::FrameBuffer::create(4, 4, 30);
    ASSERT_TRUE(sender);
    auto shmem = sc::SharedMemory::open(SharedMemoryName);
    ASSERT_TRUE(shmem);
    sc::NamedMutex mutex(NamedMutexName);
    const auto* bytes = static_cast<const uint8_t*>(shmem.get());
    TestImage image{};
    for (size_t i = 0; i < image.size(); ++i) image[i] = static_cast<uint8_t>(i + 1);

    for (uint64_t counter = 1; counter <= 2; ++counter) {
        sender.write(image.data());
        const std::lock_guard<sc::NamedMutex> lock(mutex);
        LegacyHeader header{};
        std::memcpy(&header, bytes, sizeof(header));
        ASSERT_GE(header.image_offset, sizeof(LegacyHeader));
        ASSERT_LE(header.image_offset + image.size(), shmem.size());
        EXPECT_EQ(header.width, 4);
        EXPECT_EQ(header.height, 4);
        EXPECT_EQ(header.framerate, 30.0f);
        EXPECT_EQ(header.frame_counter, counter);
        EXPECT_EQ(std::memcmp(bytes + header.image_offset, image.data(), image.size()), 0);
    }
}

TEST(FrameBuffer, AttachSeesCurrentFrameImmediately) {
    auto sender = sc::FrameBuffer::create(4, 4);
    ASSERT_TRUE(sender);
    for (int i = 0; i < 3; ++i) sender.write(TestImage{}.data());
    auto receiver = sc::FrameBuffer::open();
    ASSERT_TRUE(receiver);

    const auto started = Clock::now();
    const bool ready = receiver.waitForNewFrame(0, 0.5f);
    const auto elapsed = Clock::now() - started;
    EXPECT_TRUE(ready);
    EXPECT_EQ(receiver.frameCounter(), 3u);
    EXPECT_LT(std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count(), 5'000);
}

TEST(FrameBuffer, StaleCounterAfterRestartReturnsImmediately) {
    auto sender = sc::FrameBuffer::create(4, 4);
    ASSERT_TRUE(sender);
    for (int i = 0; i < 3; ++i) sender.write(TestImage{}.data());
    auto receiver = sc::FrameBuffer::open();
    ASSERT_TRUE(receiver);

    const auto started = Clock::now();
    const bool ready = receiver.waitForNewFrame(5000, 0.5f);
    const auto elapsed = Clock::now() - started;
    EXPECT_TRUE(ready);
    EXPECT_EQ(receiver.frameCounter(), 3u);
    EXPECT_LT(std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count(), 5'000);
}

TEST(FrameBuffer, WriteIncreasesFrameCounter) {
    auto fb = sc::FrameBuffer::create(320, 240, 60);
    EXPECT_EQ( fb.frameCounter(), 0 );

    std::vector<uint8_t> image(320 * 240 * 3, 255);
    fb.write(image.data());
    EXPECT_EQ( fb.frameCounter(), 1 );

    fb.write(image.data());
    EXPECT_EQ( fb.frameCounter(), 2 );
}

TEST(FrameBuffer, WriteAndRead) {
    const auto TestPatternR = [](int x, int y) { return (uint8_t)((x + y) & 0xff); };
    const auto TestPatternG = [](int x, int y) { return (uint8_t)((x - y) & 0xff); };
    const auto TestPatternB = [](int x, int y) { return (uint8_t)((x * y) & 0xff); };

    auto fb = sc::FrameBuffer::create(320, 240, 60);

    std::vector<uint8_t> src(320 * 240 * 3, 111);
    std::vector<uint8_t> dest(320 * 240 * 3, 222);
    for (int y = 0; y < 240; y++)
    {
        for (int x = 0; x < 320; x++)
        {
            // Top to Bottom, BGR order
            std::size_t addr = 3 * (x + y * 320);
            src[addr + 0] = TestPatternB(x, y);
            src[addr + 1] = TestPatternG(x, y);
            src[addr + 2] = TestPatternR(x, y);
        }
    }

    fb.write(src.data());

    uint64_t frame_counter = 0;
    fb.transferToDIB(dest.data(), &frame_counter);
    EXPECT_EQ( frame_counter, 1 );

    int error_count = 0;
    for (int y = 0; y < 240; y++)
    {
        for (int x = 0; x < 320; x++)
        {
            // Bottom to Top, BGR order
            std::size_t addr = 3 * (x + (239 - y) * 320);
            if (dest[addr + 0] != TestPatternB(x, y) ||
                dest[addr + 1] != TestPatternG(x, y) ||
                dest[addr + 2] != TestPatternR(x, y))
            {
                error_count += 1;
            }
        }
    }
    EXPECT_EQ( error_count, 0 );
}

TEST(FrameBuffer, DeactivateTurnsActiveFlagOff) {
    auto sender = sc::FrameBuffer::create(320, 240, 60);
    auto receiver = sc::FrameBuffer::open();
    sender.deactivate();

    EXPECT_TRUE( sender );
    EXPECT_NE( sender.handle(), nullptr );
    EXPECT_EQ( sender.width(), 320 );
    EXPECT_EQ( sender.height(), 240 );
    EXPECT_EQ( sender.framerate(), 60.0f );
    EXPECT_EQ( sender.frameCounter(), 0 );
    EXPECT_EQ( sender.active(), false );
    EXPECT_TRUE( receiver );
    EXPECT_EQ( receiver.active(), false );
}

TEST(FrameBuffer, WaitForNewFrameTimesOut) {
    const float TIMEOUT_TIME = 0.3f;
    auto fb = sc::FrameBuffer::create(320, 240, 60);

    std::atomic<int> pos = 0;
    std::thread th([&]{
        bool ret = fb.waitForNewFrame(0, TIMEOUT_TIME);
        EXPECT_EQ( ret, true );
        pos = 1;
    });

    sc::Timer::sleep(0.01f);
    EXPECT_EQ( pos, 0 );
    sc::Timer::sleep(TIMEOUT_TIME + 0.1f);
    EXPECT_EQ( pos, 1 );
    th.join();
}

TEST(FrameBuffer, WaitForNewFrameStopsAfterNewFrameArrived) {
    const float TIMEOUT_TIME = 2.0f;
    auto fb = sc::FrameBuffer::create(320, 240, 60);

    auto frame_count = fb.frameCounter();
    std::atomic<int> pos = 0;
    std::thread th([&]{
        bool ret = fb.waitForNewFrame(frame_count, TIMEOUT_TIME);
        EXPECT_EQ( ret, true );
        pos = 1;
    });

    sc::Timer::sleep(0.1f);
    EXPECT_EQ( pos, 0 );

    std::vector<uint8_t> image(320 * 240 * 3, 255);
    fb.write(image.data());
    sc::Timer::sleep(0.1f);
    EXPECT_EQ( pos, 1 );
    th.join();
}

TEST(FrameBuffer, WaitForNewFrameStopsWhenDeactivated) {
    const float TIMEOUT_TIME = 2.0f;
    auto fb = sc::FrameBuffer::create(320, 240, 60);

    auto frame_count = fb.frameCounter();
    std::atomic<int> pos = 0;
    std::thread th([&]{
        bool ret = fb.waitForNewFrame(frame_count, TIMEOUT_TIME);
        EXPECT_EQ( ret, false );
        pos = 1;
    });

    sc::Timer::sleep(0.1f);
    EXPECT_EQ( pos, 0 );

    std::vector<uint8_t> image(320 * 240 * 3, 255);
    fb.deactivate();
    sc::Timer::sleep(0.1f);
    EXPECT_EQ( pos, 1 );
    th.join();
}

TEST(FrameBuffer, WaitForNewFrameStopsWhenSenderWatchdogTimeouts) {
    const float TEST_TIMEOUT = sc::FrameBuffer::WATCHDOG_TIMEOUT + 1.0f;
    auto fb = sc::FrameBuffer::create(320, 240, 60);

    std::atomic<int> pos = 0;
    std::thread th([&]{
        auto receiver = sc::FrameBuffer::open();
        auto frame_count = receiver.frameCounter();
        bool ret = receiver.waitForNewFrame(frame_count, TEST_TIMEOUT);
        EXPECT_EQ( ret, false );
        pos = 1;
    });

    sc::Timer::sleep(0.1f);
    EXPECT_EQ( pos, 0 );

    fb.release();
    sc::Timer::sleep(0.1f);
    EXPECT_EQ( pos, 0 );

    sc::Timer::sleep(WATCHDOG_DETECTION_WAIT - 0.1f);
    EXPECT_EQ( pos, 1 );
    th.join();
}

TEST(FrameBuffer, ReleaseInvalidatesItself) {
    auto fb = sc::FrameBuffer::create(320, 240, 60);
    fb.release();

    EXPECT_FALSE( fb );
    EXPECT_EQ( fb.handle(), nullptr );
    EXPECT_EQ( fb.width(), 0 );
    EXPECT_EQ( fb.height(), 0 );
    EXPECT_EQ( fb.framerate(), 0.0f );
    EXPECT_EQ( fb.frameCounter(), 0 );
    EXPECT_EQ( fb.active(), false );
    EXPECT_EQ( fb.connected(), false );
}

TEST(FrameBuffer, ReleaseOnReceiverDisconnects) {
    auto sender = sc::FrameBuffer::create(320, 240, 60);
    auto receiver = sc::FrameBuffer::open();
    receiver.release();

    EXPECT_FALSE( receiver );
    EXPECT_EQ( receiver.handle(), nullptr );
    EXPECT_EQ( receiver.width(), 0 );
    EXPECT_EQ( receiver.height(), 0 );
    EXPECT_EQ( receiver.framerate(), 0.0f );
    EXPECT_EQ( receiver.frameCounter(), 0 );
    EXPECT_EQ( receiver.active(), false );
    EXPECT_EQ( receiver.connected(), false );

    EXPECT_TRUE( sender );
    EXPECT_NE( sender.handle(), nullptr );
    EXPECT_EQ( sender.width(), 320 );
    EXPECT_EQ( sender.height(), 240 );
    EXPECT_EQ( sender.framerate(), 60.0f );
    EXPECT_EQ( sender.active(), true );
}

TEST(FrameBuffer, SenderDetectsReceiversDisconnection) {
    auto sender = sc::FrameBuffer::create(320, 240, 60);
    auto receiver = sc::FrameBuffer::open();
    EXPECT_TRUE( sender.connected() );
    receiver.release();

    sc::Timer::sleep(WATCHDOG_DETECTION_WAIT);

    EXPECT_FALSE( sender.connected() );
}

TEST(FrameBuffer, PeekReadsHeaderWithoutConnectingOrBlockingRecreate) {
    int width = 0, height = 0;
    float framerate = 0.0f;
    bool active = false;
    EXPECT_FALSE( sc::FrameBuffer::peek(&width, &height, &framerate, &active) );

    {
        auto sender = sc::FrameBuffer::create(320, 240, 60);
        EXPECT_TRUE( sc::FrameBuffer::peek(&width, &height, &framerate, &active) );
        EXPECT_EQ( width, 320 );
        EXPECT_EQ( height, 240 );
        EXPECT_EQ( framerate, 60.0f );
        EXPECT_TRUE( active );
        EXPECT_FALSE( sender.connected() );

        sender.deactivate();
        EXPECT_TRUE( sc::FrameBuffer::peek(&width, &height, &framerate, &active) );
        EXPECT_FALSE( active );
    }

    auto recreated = sc::FrameBuffer::create(640, 480, 30);
    EXPECT_TRUE( recreated );
}

TEST(FrameBuffer, OpenMatchingRejectsMismatchAndInactive) {
    {
        auto sender = sc::FrameBuffer::create(640, 480, 60);
        auto mismatched = sc::FrameBuffer::openMatching(320, 240);
        EXPECT_FALSE( mismatched );
        EXPECT_FALSE( sender.connected() );

        // Control: plain open() without dimension check marks the sender connected.
        auto plain = sc::FrameBuffer::open();
        EXPECT_TRUE( plain );
        EXPECT_TRUE( sender.connected() );
    }
    {
        auto sender = sc::FrameBuffer::create(320, 240, 60);
        sender.deactivate();
        auto inactive = sc::FrameBuffer::openMatching(320, 240);
        EXPECT_FALSE( inactive );
        EXPECT_FALSE( sender.connected() );
    }
}

} //namespace FrameBufferTest
