// Minimal stand-in for MMDVMHost's Log.h: logging is a no-op.
#ifndef LOG_H
#define LOG_H
void Log(int level, const char* fmt, ...);
#define LogMessage(...) ((void)0)
#define LogDebug(...)   ((void)0)
#define LogInfo(...)    ((void)0)
#define LogWarning(...) ((void)0)
#define LogError(...)   ((void)0)
#define LogFatal(...)   ((void)0)
#endif
