/* lala_prefix.h — replaces Syphon_Prefix.pch when compiling the vendored Syphon
 * core flat (not as an Xcode framework). Force-included via `-include`. */
#ifndef LALA_SYPHON_PREFIX_H
#define LALA_SYPHON_PREFIX_H

#ifdef __OBJC__
    #import <Cocoa/Cocoa.h>
    #import <CoreVideo/CoreVideo.h>
    #import <IOSurface/IOSurface.h>

    #ifdef DEBUG
        #define SYPHONLOG(format, ...)  NSLog(@"SYPHON DEBUG: %@: %@", NSStringFromClass([self class]), [NSString stringWithFormat:format, ##__VA_ARGS__]);
    #else
        #define SYPHONLOG(format, ...)
    #endif
#endif

#endif /* LALA_SYPHON_PREFIX_H */
