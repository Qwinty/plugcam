#include <softcamcore/Watchdog.h>
#include <gtest/gtest.h>

#include <atomic>
#include <thread>
#include <chrono>
#include <future>


namespace WatchdogTest {
namespace sc = softcam;

#define SLEEP_S(sec) \
        std::this_thread::sleep_for(std::chrono::milliseconds((int)((sec) * 1000)))


template <typename Predicate>
bool waitFor(Predicate ready)
{
    using namespace std::chrono;
    const auto deadline = steady_clock::now() + milliseconds(500);
    while (!ready())
    {
        if (steady_clock::now() >= deadline)
        {
            return false;
        }
        std::this_thread::sleep_for(milliseconds(10));
    }
    return true;
}

TEST(Watchdog, Basic)
{
    const float HEARTBEAT_INTERVAL = 0.01f;
    const float MONITOR_INTERVAL = 0.01f;
    const float MONITOR_TIMEOUT = 0.20f;

    std::atomic<unsigned>   signal = 0;

    auto heartbeat = sc::Watchdog::createHeartbeat(
                        HEARTBEAT_INTERVAL,
                        [&] { ++signal; });
    auto monitor = sc::Watchdog::createMonitor(
                        MONITOR_INTERVAL,
                        MONITOR_TIMEOUT,
                        [&] { return signal.load(); });

    SLEEP_S(MONITOR_INTERVAL * 2);
    EXPECT_EQ( monitor.alive(), true );

    SLEEP_S(MONITOR_TIMEOUT * 2);
    EXPECT_EQ( monitor.alive(), true );

    heartbeat.stop();

    SLEEP_S(MONITOR_TIMEOUT + MONITOR_INTERVAL * 3);
    EXPECT_EQ( monitor.alive(), false );
}

TEST(Watchdog, Constructors)
{
    {
        sc::Watchdog wd;
        EXPECT_EQ( wd.alive(), false );
    }
    {
        sc::Watchdog hb = sc::Watchdog::createHeartbeat(0.1f, []{});
        EXPECT_EQ( hb.alive(), true );
    }
    {
        sc::Watchdog mon = sc::Watchdog::createMonitor(0.1f, 1.0f, []{ return 0; });
        EXPECT_EQ( mon.alive(), true );
    }
}

TEST(Watchdog, HeartbeatStops)
{
    auto heartbeat = sc::Watchdog::createHeartbeat(0.1f, []{});

    EXPECT_EQ( heartbeat.alive(), true );

    heartbeat.stop();
    EXPECT_EQ( heartbeat.alive(), false );
}

TEST(Watchdog, MonitorStops)
{
    auto monitor = sc::Watchdog::createMonitor(0.1f, 1.0f, [] { return 0; });

    EXPECT_EQ( monitor.alive(), true );

    monitor.stop();
    EXPECT_EQ( monitor.alive(), false );
}

TEST(Watchdog, HeartbeatStopInterruptsInterval)
{
    using namespace std::chrono;
    std::promise<void> first_tick;
    auto ready = first_tick.get_future();
    auto heartbeat = sc::Watchdog::createHeartbeat(0.1f, [&, first = true]() mutable
    {
        if (first)
        {
            first = false;
            first_tick.set_value();
        }
    });

    ASSERT_EQ( ready.wait_for(seconds(1)), std::future_status::ready );
    std::this_thread::sleep_for(milliseconds(10));
    auto start = steady_clock::now();
    heartbeat.stop();
    const auto elapsed = duration_cast<microseconds>(steady_clock::now() - start);
    EXPECT_LT( elapsed.count(), 30000 );
}

TEST(Watchdog, MonitorDestructorInterruptsInterval)
{
    using namespace std::chrono;
    std::promise<void> first_tick;
    auto ready = first_tick.get_future();
    steady_clock::time_point start;
    {
        auto monitor = sc::Watchdog::createMonitor(0.1f, 0.5f, [&, reads = 0]() mutable
        {
            if (++reads == 2)
            {
                first_tick.set_value();
            }
            return 0u;
        });

        ASSERT_EQ( ready.wait_for(seconds(1)), std::future_status::ready );
        std::this_thread::sleep_for(milliseconds(10));
        start = steady_clock::now();
    }
    const auto elapsed = duration_cast<microseconds>(steady_clock::now() - start);
    EXPECT_LT( elapsed.count(), 30000 );
}

TEST(Watchdog, HeartbeatUpdatesSignal)
{
    const float HEARTBEAT_INTERVAL = 0.01f;

    std::atomic<unsigned>   signal = 0;

    auto heartbeat = sc::Watchdog::createHeartbeat(
                        HEARTBEAT_INTERVAL,
                        [&] { ++signal; });

    ASSERT_TRUE( waitFor([&] { return signal.load() != 0; }) );
    EXPECT_EQ( heartbeat.alive(), true );
    const auto first_value = signal.load();

    ASSERT_TRUE( waitFor([&] { return signal.load() != first_value; }) );
    EXPECT_EQ( heartbeat.alive(), true );

    heartbeat.stop();
    const auto stopped_value = signal.load();
    EXPECT_EQ( heartbeat.alive(), false );

    SLEEP_S(HEARTBEAT_INTERVAL * 3);
    EXPECT_EQ( stopped_value, signal.load() );
}

TEST(Watchdog, MonitorContinues)
{
    const float MONITOR_INTERVAL = 0.01f;
    const float MONITOR_TIMEOUT = 0.20f;

    std::atomic<unsigned>   signal = 0;

    auto monitor = sc::Watchdog::createMonitor(
                        MONITOR_INTERVAL,
                        MONITOR_TIMEOUT,
                        [&] { return signal.load(); });

    for (int i = 0; i < 2 * MONITOR_TIMEOUT / MONITOR_INTERVAL; i++)
    {
        SLEEP_S(MONITOR_INTERVAL);
        ++signal;
        EXPECT_EQ( monitor.alive(), true );
    }
}

TEST(Watchdog, MonitorTimeouts)
{
    const float MONITOR_INTERVAL = 0.01f;
    const float MONITOR_TIMEOUT = 0.20f;

    auto monitor = sc::Watchdog::createMonitor(
                        MONITOR_INTERVAL,
                        MONITOR_TIMEOUT,
                        [&] { return 0; });

    SLEEP_S(MONITOR_INTERVAL * 3);
    EXPECT_EQ( monitor.alive(), true );

    SLEEP_S(MONITOR_TIMEOUT);
    EXPECT_EQ( monitor.alive(), false );
}

TEST(Watchdog, MonitorDetectsRevival)
{
    const float HEARTBEAT_INTERVAL = 0.01f;
    const float MONITOR_INTERVAL = 0.01f;
    const float MONITOR_TIMEOUT = 0.20f;

    std::atomic<unsigned>   signal = 0;

    auto monitor = sc::Watchdog::createMonitor(
                        MONITOR_INTERVAL,
                        MONITOR_TIMEOUT,
                        [&] { return signal.load(); });

    SLEEP_S(MONITOR_TIMEOUT * 2);
    EXPECT_EQ( monitor.alive(), false );

    auto heartbeat = sc::Watchdog::createHeartbeat(
                        HEARTBEAT_INTERVAL,
                        [&] { ++signal; });

    EXPECT_TRUE( waitFor([&] { return monitor.alive(); }) );
}

} //namespace WatchdogTest
