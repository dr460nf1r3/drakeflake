#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>
#include <QtQml/QQmlEngine>
#include <QtQml/qqml.h>

extern "C" void drakeflake_quiet_engine() {
    for (QWindow *window : QGuiApplication::topLevelWindows()) {
        if (QQmlEngine *engine = qmlEngine(window))
            engine->setOutputWarningsToStandardError(false);
    }
}
