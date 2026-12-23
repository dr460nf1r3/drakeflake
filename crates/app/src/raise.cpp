#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>

namespace {
// Qt warns about raise() on platforms where a window cannot raise itself, such as Wayland.
bool can_raise() {
    const QString platform = QGuiApplication::platformName();
    return platform == QLatin1String("xcb") || platform == QLatin1String("cocoa");
}
} // namespace

// Qt's Wayland plugin takes the token from the environment only. It is removed again for programs
// the app starts later.
extern "C" void drakeflake_raise_window(const char *token) {
    for (QWindow *window : QGuiApplication::topLevelWindows()) {
        if (!window->property("vibrancy").isValid())
            continue;
        if (window->windowStates() & Qt::WindowMinimized)
            window->setWindowStates(window->windowStates() & ~Qt::WindowMinimized);
        if (can_raise())
            window->raise();
        if (token)
            qputenv("XDG_ACTIVATION_TOKEN", token);
        window->requestActivate();
        qunsetenv("XDG_ACTIVATION_TOKEN");
    }
}
