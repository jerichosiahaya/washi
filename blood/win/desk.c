// The parts of a desktop note that Blood's `ui` library does not have on Windows:
// a tray icon, one running copy, dragging by the paper, and a window that is not always on top.
#include <windows.h>
#include <shellapi.h>
#include <dwmapi.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define CLASS_NAME L"WashiBloodTray"
#define WM_TRAY (WM_APP + 1)
#define WM_FIND (WM_APP + 2)
enum { FIND = 1, OPEN_TEST = 2, CLOSE_TEST = 4, QUIT = 8 };

// From Blood's `ui` library.
void *blood_win_hwnd_for_host(uint64_t host);
void blood_win_wake_ui(void);

static const uint8_t regular[] = {
#embed "../assets/Gaegu-Regular.ttf"
};
static const uint8_t bold[] = {
#embed "../assets/Gaegu-Bold.ttf"
};
// Drawn by art/card.py.
static const uint8_t card[] = {
#embed "../assets/card.rgba"
};

static HWND tray;
static HMENU menu;
static UINT taskbar_created;
static uint32_t asked;

static void ask(uint32_t what) {
    asked |= what;
    blood_win_wake_ui();
}

static void tray_icon(DWORD action) {
    NOTIFYICONDATAW d = { .cbSize = sizeof d, .hWnd = tray, .uID = 1, .uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP, .uCallbackMessage = WM_TRAY };
    d.hIcon = LoadImageW(GetModuleHandleW(NULL), MAKEINTRESOURCEW(1), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_SHARED);
    wcscpy_s(d.szTip, ARRAYSIZE(d.szTip), L"Washi");
    Shell_NotifyIconW(action, &d);
}

static LRESULT CALLBACK tray_proc(HWND w, UINT m, WPARAM wp, LPARAM lp) {
    if (m == WM_FIND || (m == WM_TRAY && lp == WM_LBUTTONUP)) {
        ask(FIND);
    } else if (m == WM_TRAY && lp == WM_RBUTTONUP) {
        POINT at;
        GetCursorPos(&at);
        SetForegroundWindow(w); // or the menu stays open after a click elsewhere
        ask((uint32_t)TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, at.x, at.y, 0, w, NULL));
    } else if (m == taskbar_created && m != 0) {
        tray_icon(NIM_ADD);
    } else {
        return DefWindowProcW(w, m, wp, lp);
    }
    return 0;
}

// Returns 0 when another copy is already running, after asking it to show its note.
uint32_t washi_start(void) {
    CreateMutexW(NULL, FALSE, L"Local\\WashiBlood");
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        HWND first = FindWindowW(CLASS_NAME, NULL);
        DWORD pid = 0;
        GetWindowThreadProcessId(first, &pid);
        AllowSetForegroundWindow(pid);
        PostMessageW(first, WM_FIND, 0, 0);
        return 0;
    }
    // Each Blood window would also keep a 16 MB colour-fringed glyph sheet, which text on a
    // see-through window can't use.
    SetEnvironmentVariableA("BLOOD_UI_CLEARTYPE", "0");
    WNDCLASSW c = { .lpfnWndProc = tray_proc, .hInstance = GetModuleHandleW(NULL), .lpszClassName = CLASS_NAME };
    RegisterClassW(&c);
    taskbar_created = RegisterWindowMessageW(L"TaskbarCreated");
    tray = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS_NAME, L"Washi", WS_POPUP, 0, 0, 0, 0, NULL, NULL, c.hInstance, NULL);
    menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, FIND, L"Find my note");
    AppendMenuW(menu, MF_SEPARATOR, 0, NULL);
    AppendMenuW(menu, MF_STRING, OPEN_TEST, L"Open 7 test notes");
    AppendMenuW(menu, MF_STRING, CLOSE_TEST, L"Close test notes");
    AppendMenuW(menu, MF_SEPARATOR, 0, NULL);
    AppendMenuW(menu, MF_STRING, QUIT, L"Quit Washi");
    tray_icon(NIM_ADD);
    return 1;
}

void washi_stop(void) { tray_icon(NIM_DELETE); }

// What the tray menu asked for since the last call.
uint32_t washi_take(void) {
    uint32_t a = asked;
    asked = 0;
    return a;
}

// DirectWrite reads fonts from files, so the handwriting goes into the temporary folder.
// Returns the length of the path, or 0.
uint64_t washi_font(uint32_t which, uint8_t *path, size_t cap) {
    wchar_t dir[MAX_PATH], file[MAX_PATH + 32];
    if (!GetTempPathW(MAX_PATH, dir)) return 0;
    swprintf_s(file, ARRAYSIZE(file), L"%sWashi-Gaegu-%d.ttf", dir, which ? 700 : 400);
    const uint8_t *data = which ? bold : regular;
    DWORD size = which ? sizeof bold : sizeof regular, done = 0;
    HANDLE f = CreateFileW(file, GENERIC_WRITE, FILE_SHARE_READ, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) return 0;
    BOOL ok = WriteFile(f, data, size, &done, NULL) && done == size;
    CloseHandle(f);
    int n = ok ? WideCharToMultiByte(CP_UTF8, 0, file, -1, (char *)path, (int)cap, NULL, NULL) : 0;
    return n > 1 ? (uint64_t)(n - 1) : 0;
}

uint64_t washi_card(uint8_t *pixels, size_t cap) {
    if (cap < sizeof card) return 0;
    memcpy(pixels, card, sizeof card);
    return sizeof card;
}

void washi_top(uint64_t host, uint32_t on) {
    HWND w = blood_win_hwnd_for_host(host);
    if (w) SetWindowPos(w, on ? HWND_TOPMOST : HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
}

enum { SAVED = 0, CENTER = 1, GRID = 2 };

// Blood opens the note as a panel: always on top, with Windows 11's round corners and border.
void washi_dress(uint64_t host, int32_t x, int32_t y, uint32_t place, uint32_t top) {
    HWND w = blood_win_hwnd_for_host(host);
    if (!w) return;
    int square = 1; // DWMWCP_DONOTROUND
    DwmSetWindowAttribute(w, 33, &square, sizeof square); // DWMWA_WINDOW_CORNER_PREFERENCE
    COLORREF none = 0xFFFFFFFE; // DWMWA_COLOR_NONE
    DwmSetWindowAttribute(w, 34, &none, sizeof none); // DWMWA_BORDER_COLOR
    RECT r;
    GetWindowRect(w, &r);
    int width = r.right - r.left, height = r.bottom - r.top;
    // A saved place counts only if the middle of the note would be on a monitor.
    POINT middle = { x + width / 2, y + height / 2 };
    if (place == SAVED && !MonitorFromPoint(middle, MONITOR_DEFAULTTONULL)) place = CENTER;
    if (place != SAVED) {
        MONITORINFO m = { .cbSize = sizeof m };
        GetMonitorInfoW(MonitorFromPoint((POINT){ 0, 0 }, MONITOR_DEFAULTTOPRIMARY), &m);
        int across = (m.rcWork.right - m.rcWork.left) / width;
        if (across < 1) across = 1;
        int i = x;
        x = place == GRID ? m.rcWork.left + i % across * width : (m.rcWork.left + m.rcWork.right - width) / 2;
        y = place == GRID ? m.rcWork.top + i / across * height : (m.rcWork.top + m.rcWork.bottom - height) / 2;
    }
    SetWindowPos(w, top ? HWND_TOPMOST : HWND_NOTOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
}

// Hands the press to Windows, which then moves the window with the mouse.
void washi_drag(uint64_t host) {
    HWND w = blood_win_hwnd_for_host(host);
    if (!w || !(GetAsyncKeyState(GetSystemMetrics(SM_SWAPBUTTON) ? VK_RBUTTON : VK_LBUTTON) & 0x8000)) return;
    ReleaseCapture();
    POINT at;
    GetCursorPos(&at);
    PostMessageW(w, WM_NCLBUTTONDOWN, HTCAPTION, MAKELPARAM(at.x, at.y));
}

// Brings the note back in front, and back on screen if a monitor is gone.
void washi_front(uint64_t host) {
    HWND w = blood_win_hwnd_for_host(host);
    if (!w) return;
    if (!MonitorFromWindow(w, MONITOR_DEFAULTTONULL)) {
        washi_dress(host, 0, 0, CENTER, (GetWindowLongPtrW(w, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0);
    }
    SetWindowPos(w, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
    SetForegroundWindow(w);
}

uint32_t washi_spot(uint64_t host, int32_t *x, int32_t *y) {
    HWND w = blood_win_hwnd_for_host(host);
    RECT r;
    if (!w || IsIconic(w) || !GetWindowRect(w, &r)) return 0;
    *x = r.left;
    *y = r.top;
    return 1;
}
