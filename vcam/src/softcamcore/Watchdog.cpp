#include "Watchdog.h"

#include <windows.h>
#include <atomic>
#include <cmath>
#include <system_error>
#include <thread>
#include "Misc.h"


namespace softcam {

struct Watchdog::Worker
{
    const HANDLE        m_quit_event = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    std::atomic<bool>   m_alive = true;
    std::thread         m_thread;

    Worker()
    {
        if (!m_quit_event)
        {
            throw std::system_error(GetLastError(), std::system_category(), "CreateEventW for watchdog");
        }
    }

    ~Worker()
    {
        SetEvent(m_quit_event);
        if (m_thread.joinable())
        {
            m_thread.join();
        }
        CloseHandle(m_quit_event);
    }
};

Watchdog Watchdog::createHeartbeat(
                            float                       interval,
                            std::function<void()>       increment)
{
    Watchdog wd;
    wd.m_worker = std::make_shared<Worker>();
    auto quit_event = wd.m_worker->m_quit_event;
    auto interval_ms = static_cast<DWORD>(std::lround(interval * 1000.0f));

    wd.m_worker->m_thread = std::thread([quit_event, interval_ms, increment]
    {
        while (WaitForSingleObject(quit_event, interval_ms) == WAIT_TIMEOUT)
        {
            increment();
        }
    });

    return wd;
}

Watchdog Watchdog::createMonitor(
                            float                       interval,
                            float                       timeout,
                            std::function<unsigned()>   read)
{
    Watchdog wd;
    wd.m_worker = std::make_shared<Worker>();
    auto monitor = wd.m_worker.get();
    auto interval_ms = static_cast<DWORD>(std::lround(interval * 1000.0f));

    monitor->m_thread = std::thread([monitor, interval_ms, timeout, read]
    {
        unsigned last_value = read();
        Timer timer;
        while (WaitForSingleObject(monitor->m_quit_event, interval_ms) == WAIT_TIMEOUT)
        {
            unsigned value = read();
            if (last_value != value)
            {
                last_value = value;
                monitor->m_alive = true;
                timer.reset();
            }
            if (timeout < timer.get())
            {
                monitor->m_alive = false;
            }
        }
    });

    return wd;
}

void Watchdog::stop()
{
    m_worker.reset();
}

bool Watchdog::alive() const
{
    return m_worker && m_worker->m_alive.load();
}

} //namespace softcam
