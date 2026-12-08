/* lala_syphon.m — see lala_syphon.h. */
#import "lala_syphon.h"
#import "SyphonServerBase.h"
#import "SyphonClientBase.h"
#import "SyphonServerDirectory.h"
#import "SyphonPrivate.h"

/* The framework's subclassing header imports module-style (<Syphon/…>); we
 * compile the sources flat, so redeclare the protected methods here. */
@interface SyphonServerBase (LalaSubclassing)
- (IOSurfaceRef)newSurfaceForWidth:(size_t)width height:(size_t)height options:(NSDictionary *)options;
- (void)destroySurface;
- (void)publish;
@end

@interface SyphonClientBase (LalaSubclassing)
- (IOSurfaceRef)newSurface;
- (void)invalidateFrame;
@end

/* Server and client handles are plain retained Obj-C objects. */

static void *retain_obj(id obj) {
    return (__bridge_retained void *)obj;
}

void *lala_syphon_server_new(const char *name) {
    NSString *nsName = name ? [NSString stringWithUTF8String:name] : @"Lala Lai";
    SyphonServerBase *server = [[SyphonServerBase alloc] initWithName:nsName options:nil];
    return server ? retain_obj(server) : NULL;
}

void *lala_syphon_server_new_private(const char *name) {
    NSString *nsName = name ? [NSString stringWithUTF8String:name] : @"Lala Lai";
    SyphonServerBase *server = [[SyphonServerBase alloc] initWithName:nsName
                                                             options:@{SyphonServerOptionIsPrivate: @YES}];
    return server ? retain_obj(server) : NULL;
}

char *lala_syphon_server_description_json(void *server) {
    if (!server) return NULL;
    SyphonServerBase *s = (__bridge SyphonServerBase *)server;
    NSData *json = [NSJSONSerialization dataWithJSONObject:s.serverDescription options:0 error:nil];
    if (!json) return NULL;
    NSString *text = [[NSString alloc] initWithData:json encoding:NSUTF8StringEncoding];
    return strdup([text UTF8String] ?: "");
}

int lala_syphon_server_has_clients(void *server) {
    if (!server) return 0;
    SyphonServerBase *s = (__bridge SyphonServerBase *)server;
    return s.hasClients ? 1 : 0;
}

IOSurfaceRef lala_syphon_server_surface(void *server, size_t width, size_t height) {
    if (!server) return NULL;
    SyphonServerBase *s = (__bridge SyphonServerBase *)server;
    IOSurfaceRef surface = [s newSurfaceForWidth:width height:height options:nil];
    return surface ? (IOSurfaceRef)CFRetain(surface) : NULL;
}

void lala_syphon_server_publish(void *server) {
    if (!server) return;
    SyphonServerBase *s = (__bridge SyphonServerBase *)server;
    [s publish];
}

void lala_syphon_server_stop(void *server) {
    if (!server) return;
    SyphonServerBase *s = (__bridge SyphonServerBase *)server;
    [s stop];
    CFRelease(server);
}

char *lala_syphon_server_list_json(void) {
    NSArray *servers = [[SyphonServerDirectory sharedDirectory] servers];
    NSMutableArray *out = [NSMutableArray arrayWithCapacity:servers.count];
    for (NSDictionary *desc in servers) {
        NSString *uuid = desc[SyphonServerDescriptionUUIDKey];
        NSString *name = desc[SyphonServerDescriptionNameKey];
        NSString *app = desc[SyphonServerDescriptionAppNameKey];
        if (![uuid isKindOfClass:[NSString class]]) continue;
        [out addObject:@{
            @"uuid": uuid,
            @"name": name ?: @"",
            @"app": app ?: @"",
        }];
    }
    NSData *json = [NSJSONSerialization dataWithJSONObject:out options:0 error:nil];
    if (!json) return strdup("[]");
    NSString *text = [[NSString alloc] initWithData:json encoding:NSUTF8StringEncoding];
    return strdup([text UTF8String] ?: "[]");
}

static void *client_from_desc(NSDictionary *desc) {
    if (!desc) return NULL;
    SyphonClientBase *client = [[SyphonClientBase alloc] initWithServerDescription:desc options:nil newFrameHandler:nil];
    return client ? retain_obj(client) : NULL;
}

void *lala_syphon_client_new(const char *uuid) {
    if (!uuid) return NULL;
    NSString *want = [NSString stringWithUTF8String:uuid];
    NSDictionary *match = nil;
    for (NSDictionary *desc in [[SyphonServerDirectory sharedDirectory] servers]) {
        if ([desc[SyphonServerDescriptionUUIDKey] isEqualToString:want]) { match = desc; break; }
    }
    return client_from_desc(match);
}

void *lala_syphon_client_new_from_json(const char *descriptionJson) {
    if (!descriptionJson) return NULL;
    NSString *text = [NSString stringWithUTF8String:descriptionJson];
    NSData *data = [text dataUsingEncoding:NSUTF8StringEncoding];
    NSDictionary *desc = [NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
    if (![desc isKindOfClass:[NSDictionary class]]) return NULL;
    return client_from_desc(desc);
}

int lala_syphon_client_has_frame(void *client) {
    if (!client) return 0;
    SyphonClientBase *c = (__bridge SyphonClientBase *)client;
    return c.hasNewFrame ? 1 : 0;
}

int lala_syphon_client_is_valid(void *client) {
    if (!client) return 0;
    SyphonClientBase *c = (__bridge SyphonClientBase *)client;
    return c.isValid ? 1 : 0;
}

IOSurfaceRef lala_syphon_client_surface(void *client) {
    if (!client) return NULL;
    SyphonClientBase *c = (__bridge SyphonClientBase *)client;
    IOSurfaceRef surface = [c newSurface];
    if (surface) {
        CFRetain(surface);
        [c invalidateFrame];
    }
    return surface;
}

void lala_syphon_client_stop(void *client) {
    if (!client) return;
    SyphonClientBase *c = (__bridge SyphonClientBase *)client;
    [c stop];
    CFRelease(client);
}

void lala_free_string(char *s) {
    free(s);
}

void lala_syphon_pump_runloop(double seconds) {
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:seconds]];
}

char *lala_syphon_debug(void *server) {
    SyphonServerBase *s = (__bridge SyphonServerBase *)server;
    NSDictionary *desc = s.serverDescription;
    NSUInteger count = [[SyphonServerDirectory sharedDirectory] servers].count;
    NSString *text = [NSString stringWithFormat:@"uuid=%@ clients=%d directory=%lu",
                      desc[SyphonServerDescriptionUUIDKey], (int)s.hasClients, (unsigned long)count];
    return strdup([text UTF8String]);
}
