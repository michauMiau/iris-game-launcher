#ifndef MICROPROFILE_H
#define MICROPROFILE_H
#define MICROPROFILE_SCOPEI(group, name, color)
#define MICROPROFILE_META_CPU(...)
#define MICROPROFILE_META_MAX 8
inline void MicroProfileFlip(...) {}
inline void MicroProfileOnThreadCreate(...) {}
inline void MicroProfileShutdown(...) {}
inline void MicroProfileSetEnableAllGroups(...) {}
inline void MicroProfileSetForceEnable(...) {}
inline void MicroProfileSetForceMetaCounters(...) {}
inline void MicroProfileWebServerStart(...) {}
#endif
