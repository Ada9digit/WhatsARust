#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <algorithm>
#include <atomic>
#include <cstdint>
#include <cstring>
#include <cwctype>
#include <iterator>
#include <string>
#include <thread>
#include <unordered_map>
#include <unordered_set>
#include <vector>

namespace {
constexpr DWORD kInterval = 600;
std::atomic<bool> running{true};
std::atomic<bool> companionTopmost{false};
std::unordered_map<HWND, bool> originalTopmost;

bool readExact(HANDLE h, void* p, DWORD n, bool eof = false) {
    auto* b = static_cast<unsigned char*>(p);
    DWORD done = 0;
    while (done < n) {
        DWORD got = 0;
        if (!ReadFile(h, b + done, n - done, &got, nullptr) || !got)
            return eof && done == 0;
        done += got;
    }
    return true;
}
bool writeExact(HANDLE h, const void* p, DWORD n) {
    auto* b = static_cast<const unsigned char*>(p);
    DWORD done = 0;
    while (done < n) {
        DWORD sent = 0;
        if (!WriteFile(h, b + done, n - done, &sent, nullptr) || !sent) return false;
        done += sent;
    }
    return true;
}
bool sendJson(const char* s) {
    DWORD n = static_cast<DWORD>(std::strlen(s));
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    return writeExact(out, &n, sizeof(n)) && writeExact(out, s, n);
}
std::wstring lower(std::wstring s) {
    std::transform(s.begin(), s.end(), s.begin(),
        [](wchar_t c) { return static_cast<wchar_t>(std::towlower(c)); });
    return s;
}
bool callTitle(const std::wstring& title) {
    auto s = lower(title);
    return s.find(L"call") != s.npos || s.find(L"calling") != s.npos ||
           s.find(L"voice") != s.npos || s.find(L"video") != s.npos;
}
std::wstring processName(DWORD pid) {
    HANDLE p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if (!p) return {};
    wchar_t path[32768]{};
    DWORD n = static_cast<DWORD>(std::size(path));
    BOOL ok = QueryFullProcessImageNameW(p, 0, path, &n);
    CloseHandle(p);
    if (!ok) return {};
    std::wstring s(path, n);
    auto slash = s.find_last_of(L"\\/");
    s = slash == s.npos ? s : s.substr(slash + 1);
    auto dot = s.find_last_of(L'.');
    if (dot != s.npos) s.resize(dot);
    return lower(s);
}
bool supported(const std::wstring& s) {
    static const std::unordered_set<std::wstring> names{
        L"chrome", L"chrome_proxy", L"msedge", L"brave", L"opera",
        L"opera_gx", L"vivaldi", L"chromium"
    };
    return names.contains(s);
}
struct Window { HWND hwnd; std::wstring title; long long area; };
BOOL CALLBACK collect(HWND hwnd, LPARAM param) {
    auto* out = reinterpret_cast<std::vector<Window>*>(param);
    if (!IsWindowVisible(hwnd)) return TRUE;
    int n = GetWindowTextLengthW(hwnd);
    if (n <= 0) return TRUE;
    std::wstring title(static_cast<size_t>(n) + 1, L'\0');
    int copied = GetWindowTextW(hwnd, title.data(), n + 1);
    if (copied <= 0) return TRUE;
    title.resize(static_cast<size_t>(copied));
    const auto lowered = lower(title);
    if (lowered.find(L"whatsapp") == title.npos && lowered.find(L"whatsarust") == title.npos) return TRUE;
    DWORD pid = 0;
    GetWindowThreadProcessId(hwnd, &pid);
    if (!pid || !supported(processName(pid))) return TRUE;
    RECT r{};
    if (!GetWindowRect(hwnd, &r)) return TRUE;
    auto w = std::max<LONG>(0, r.right - r.left);
    auto h = std::max<LONG>(0, r.bottom - r.top);
    out->push_back({hwnd, title, static_cast<long long>(w) * h});
    return TRUE;
}
void setTopmost(HWND h, bool enabled) {
    SetWindowPos(h, enabled ? HWND_TOPMOST : HWND_NOTOPMOST, 0, 0, 0, 0,
                 SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
}
void restore(HWND h) {
    auto it = originalTopmost.find(h);
    if (IsWindow(h) && it != originalTopmost.end()) setTopmost(h, it->second);
}
void scan() {
    std::vector<Window> windows;
    EnumWindows(collect, reinterpret_cast<LPARAM>(&windows));
    std::unordered_set<HWND> calls;
    HWND largest = nullptr;
    long long largestArea = -1;
    for (const auto& w : windows) {
        const auto title = lower(w.title);
        if (title.find(L"whatsarust") != title.npos) {
            if (companionTopmost.load()) calls.insert(w.hwnd);
            continue;
        }
        if (callTitle(w.title)) calls.insert(w.hwnd);
        else if (w.area > largestArea) { largestArea = w.area; largest = w.hwnd; }
    }
    if (calls.empty() && windows.size() > 1)
        for (const auto& w : windows)
            if (w.hwnd != largest && lower(w.title).find(L"whatsarust") == w.title.npos) calls.insert(w.hwnd);

    for (auto it = originalTopmost.begin(); it != originalTopmost.end();) {
        if (!calls.contains(it->first)) {
            restore(it->first);
            it = originalTopmost.erase(it);
        } else ++it;
    }
    for (HWND h : calls) {
        if (!originalTopmost.contains(h)) {
            auto style = GetWindowLongPtrW(h, GWL_EXSTYLE);
            originalTopmost.emplace(h, (style & WS_EX_TOPMOST) != 0);
        }
        setTopmost(h, true);
    }
}
void scanner() {
    while (running.load()) { scan(); Sleep(kInterval); }
}
bool readMessage(HANDLE in, std::vector<char>& data) {
    uint32_t n = 0;
    if (!readExact(in, &n, sizeof(n), true) || n == 0 || n > 1024 * 1024) return false;
    data.resize(n);
    return readExact(in, data.data(), n);
}
}

int main() {
    HANDLE in = GetStdHandle(STD_INPUT_HANDLE);
    if (in == INVALID_HANDLE_VALUE) return 1;
    std::thread worker(scanner);
    sendJson("{\"type\":\"ready\"}");
    std::vector<char> data;
    while (readMessage(in, data)) {
        std::string msg(data.begin(), data.end());
        if (msg.find("\"action\"") != msg.npos && msg.find("\"stop\"") != msg.npos) break;
        if (msg.find("\"setTopmost\"") != msg.npos)
            companionTopmost.store(msg.find("\"enabled\":true") != msg.npos);
        if (!sendJson("{\"type\":\"ack\"}")) break;
    }
    running.store(false);
    worker.join();
    for (const auto& item : originalTopmost) restore(item.first);
    originalTopmost.clear();
    return 0;
}
