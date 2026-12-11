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
constexpr DWORD kInterval = 500;
std::atomic<bool> running{true};
std::atomic<bool> whatsappTopmost{false};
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
struct Window { HWND hwnd; };
BOOL CALLBACK collect(HWND hwnd, LPARAM param) {
    auto* out = reinterpret_cast<std::vector<Window>*>(param);
    if (!IsWindowVisible(hwnd)) return TRUE;
    int n = GetWindowTextLengthW(hwnd);
    if (n <= 0) return TRUE;
    std::wstring title(static_cast<size_t>(n) + 1, L'\\0');
    int copied = GetWindowTextW(hwnd, title.data(), n + 1);
    if (copied <= 0) return TRUE;
    title.resize(static_cast<size_t>(copied));
    if (lower(title).find(L"whatsapp") == title.npos) return TRUE;
    DWORD pid = 0;
    GetWindowThreadProcessId(hwnd, &pid);
    if (!pid || !supported(processName(pid))) return TRUE;
    out->push_back({hwnd});
    return TRUE;
}
void setTopmost(HWND hwnd, bool enabled) {
    SetWindowPos(hwnd, enabled ? HWND_TOPMOST : HWND_NOTOPMOST, 0, 0, 0, 0,
                 SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
}
void restore(HWND hwnd) {
    auto it = originalTopmost.find(hwnd);
    if (IsWindow(hwnd) && it != originalTopmost.end()) setTopmost(hwnd, it->second);
}
void scan() {
    std::vector<Window> windows;
    EnumWindows(collect, reinterpret_cast<LPARAM>(&windows));
    std::unordered_set<HWND> targets;
    for (const auto& w : windows) targets.insert(w.hwnd);

    for (auto it = originalTopmost.begin(); it != originalTopmost.end();) {
        if (!targets.contains(it->first) || !whatsappTopmost.load()) {
            restore(it->first);
            it = originalTopmost.erase(it);
        } else ++it;
    }
    if (!whatsappTopmost.load()) return;
    for (HWND hwnd : targets) {
        if (!originalTopmost.contains(hwnd)) {
            const auto style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            originalTopmost.emplace(hwnd, (style & WS_EX_TOPMOST) != 0);
        }
        setTopmost(hwnd, true);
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
    sendJson("{\\"type\\":\\"ready\\"}");
    std::vector<char> data;
    while (readMessage(in, data)) {
        const std::string msg(data.begin(), data.end());
        if (msg.find("\\"action\\":\\"setTopmost\\"") != msg.npos)
            whatsappTopmost.store(msg.find("\\"enabled\\":true") != msg.npos);
        if (msg.find("\\"action\\":\\"stop\\"") != msg.npos) break;
        if (!sendJson("{\\"type\\":\\"ack\\"}")) break;
    }
    running.store(false);
    worker.join();
    for (const auto& item : originalTopmost) restore(item.first);
    originalTopmost.clear();
    return 0;
}
