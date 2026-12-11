#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <string>
#include <vector>

namespace {
constexpr wchar_t kWindowClass[] = L"WhatsARusT.NativeRunner";
constexpr wchar_t kMutexName[] = L"Local\\WhatsARusT.NativeRunner";
constexpr UINT kTrayMessage = WM_APP + 1;
constexpr UINT kOpenApp = 1001;
constexpr UINT kOpenWhatsApp = 1002;
constexpr UINT kExit = 1003;
constexpr wchar_t kExtensionId[] = L"gllehlbaneemahmebmkhnjjceaaehojk";
HWND windowHandle = nullptr;
NOTIFYICONDATAW tray{};

std::wstring env(const wchar_t* name) {
    DWORD n = GetEnvironmentVariableW(name, nullptr, 0);
    if (!n) return {};
    std::wstring value(n, L'\0');
    DWORD written = GetEnvironmentVariableW(name, value.data(), n);
    if (!written || written >= n) return {};
    value.resize(written);
    return value;
}

bool fileExists(const std::wstring& path) {
    const DWORD attr = GetFileAttributesW(path.c_str());
    return attr != INVALID_FILE_ATTRIBUTES && !(attr & FILE_ATTRIBUTE_DIRECTORY);
}

std::wstring appPathFromRegistry(const wchar_t* keyPath) {
    wchar_t value[32768]{};
    DWORD bytes = sizeof(value);
    if (RegGetValueW(HKEY_LOCAL_MACHINE, keyPath, nullptr, RRF_RT_REG_SZ, nullptr,
                     value, &bytes) == ERROR_SUCCESS && fileExists(value))
        return value;
    bytes = sizeof(value);
    if (RegGetValueW(HKEY_CURRENT_USER, keyPath, nullptr, RRF_RT_REG_SZ, nullptr,
                     value, &bytes) == ERROR_SUCCESS && fileExists(value))
        return value;
    return {};
}

std::wstring browserPath() {
    for (const auto* key : {
        L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\brave.exe",
        L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe"
    }) {
        auto path = appPathFromRegistry(key);
        if (!path.empty()) return path;
    }

    const auto pf = env(L"ProgramFiles");
    const auto pfx86 = env(L"ProgramFiles(x86)");
    const auto local = env(L"LOCALAPPDATA");
    const std::vector<std::wstring> candidates = {
        pf + L"\\BraveSoftware\\Brave-Browser\\Application\\brave.exe",
        pfx86 + L"\\BraveSoftware\\Brave-Browser\\Application\\brave.exe",
        local + L"\\BraveSoftware\\Brave-Browser\\Application\\brave.exe",
        pf + L"\\Google\\Chrome\\Application\\chrome.exe",
        pfx86 + L"\\Google\\Chrome\\Application\\chrome.exe",
        local + L"\\Google\\Chrome\\Application\\chrome.exe"
    };
    for (const auto& path : candidates)
        if (fileExists(path)) return path;
    return {};
}

bool openBrowserUrl(const wchar_t* url, bool appWindow) {
    const auto browser = browserPath();
    if (browser.empty()) {
        MessageBoxW(windowHandle,
            L"Brave or Google Chrome was not found. Install one of these browsers and try again.",
            L"WhatsARusT", MB_OK | MB_ICONWARNING);
        return false;
    }

    std::wstring args = appWindow ? L"--app=\"" : L"";
    args += url;
    if (appWindow) args += L"\"";
    const auto result = reinterpret_cast<INT_PTR>(
        ShellExecuteW(nullptr, L"open", browser.c_str(), args.c_str(), nullptr, SW_SHOWNORMAL));
    if (result <= 32) {
        MessageBoxW(windowHandle, L"Could not start the browser.", L"WhatsARusT",
                    MB_OK | MB_ICONERROR);
        return false;
    }
    return true;
}

void openDashboard() {
    const std::wstring url = L"chrome-extension://" + std::wstring(kExtensionId) + L"/app.html";
    openBrowserUrl(url.c_str(), true);
}

void openWhatsApp() {
    openBrowserUrl(L"https://web.whatsapp.com/", true);
}

void showMenu() {
    HMENU menu = CreatePopupMenu();
    if (!menu) return;
    AppendMenuW(menu, MF_STRING, kOpenApp, L"Open WhatsARusT");
    AppendMenuW(menu, MF_STRING, kOpenWhatsApp, L"Open WhatsApp Web");
    AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(menu, MF_STRING, kExit, L"Exit");
    POINT point{};
    GetCursorPos(&point);
    SetForegroundWindow(windowHandle);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
                   point.x, point.y, 0, windowHandle, nullptr);
    DestroyMenu(menu);
    PostMessageW(windowHandle, WM_NULL, 0, 0);
}

void addTrayIcon(HWND hwnd) {
    tray = {};
    tray.cbSize = sizeof(tray);
    tray.hWnd = hwnd;
    tray.uID = 1;
    tray.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    tray.uCallbackMessage = kTrayMessage;
    tray.hIcon = LoadIconW(nullptr, IDI_APPLICATION);
    wcscpy_s(tray.szTip, L"WhatsARusT");
    Shell_NotifyIconW(NIM_ADD, &tray);
    tray.uVersion = NOTIFYICON_VERSION_4;
    Shell_NotifyIconW(NIM_SETVERSION, &tray);
}

LRESULT CALLBACK windowProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam) {
    switch (message) {
    case WM_CREATE:
        addTrayIcon(hwnd);
        return 0;
    case kTrayMessage:
        if (LOWORD(lParam) == WM_RBUTTONUP || LOWORD(lParam) == WM_CONTEXTMENU)
            showMenu();
        else if (LOWORD(lParam) == WM_LBUTTONDBLCLK)
            openDashboard();
        return 0;
    case WM_COMMAND:
        switch (LOWORD(wParam)) {
        case kOpenApp: openDashboard(); return 0;
        case kOpenWhatsApp: openWhatsApp(); return 0;
        case kExit: DestroyWindow(hwnd); return 0;
        }
        break;
    case WM_DESTROY:
        Shell_NotifyIconW(NIM_DELETE, &tray);
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(hwnd, message, wParam, lParam);
}
}

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE, PWSTR, int) {
    HANDLE mutex = CreateMutexW(nullptr, TRUE, kMutexName);
    if (!mutex) return 1;
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        if (HWND existing = FindWindowW(kWindowClass, nullptr))
            PostMessageW(existing, WM_COMMAND, kOpenApp, 0);
        CloseHandle(mutex);
        return 0;
    }

    WNDCLASSEXW wc{};
    wc.cbSize = sizeof(wc);
    wc.hInstance = instance;
    wc.lpfnWndProc = windowProc;
    wc.lpszClassName = kWindowClass;
    wc.hIcon = LoadIconW(nullptr, IDI_APPLICATION);
    if (!RegisterClassExW(&wc)) {
        ReleaseMutex(mutex);
        CloseHandle(mutex);
        return 1;
    }

    windowHandle = CreateWindowExW(0, kWindowClass, L"WhatsARusT", 0,
        0, 0, 0, 0, HWND_MESSAGE, nullptr, instance, nullptr);
    if (!windowHandle) {
        ReleaseMutex(mutex);
        CloseHandle(mutex);
        return 1;
    }

    openDashboard();
    MSG msg{};
    while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    ReleaseMutex(mutex);
    CloseHandle(mutex);
    return static_cast<int>(msg.wParam);
}
