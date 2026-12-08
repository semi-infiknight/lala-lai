/* lala_syphon.h — C-callable shim over the vendored Syphon framework core
 * (BSD-style license, see License.txt; upstream commit f476167).
 *
 * Lala Lai drives Syphon from Rust through this shim: a server publishes the
 * composited output surface, a client receives frames from any visible server.
 * All handles are retained Objective-C objects; surfaces are +1 CFType refs the
 * caller must CFRelease.
 */
#ifndef LALA_SYPHON_H
#define LALA_SYPHON_H

#import <Foundation/Foundation.h>
#import <IOSurface/IOSurface.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ── Server (publish the stage to other Syphon apps) ─────────────────────── */

/* Create a visible Syphon server with the given human-readable name. */
void *lala_syphon_server_new(const char *name);
/* Create a private server (invisible to the discovery directory — its
 * description must be handed to clients directly; used by tests, which have
 * no running main run loop for distributed notifications). */
void *lala_syphon_server_new_private(const char *name);
/* JSON of the server's description dictionary — feed to
 * lala_syphon_client_new_from_json for a private server. */
char *lala_syphon_server_description_json(void *server);
/* YES when at least one client is attached — only then is publishing worth it. */
int lala_syphon_server_has_clients(void *server);
/* +1 IOSurfaceRef (BGRA8) sized width×height, reused across calls at equal size. */
IOSurfaceRef lala_syphon_server_surface(void *server, size_t width, size_t height);
/* Announce the current surface as a new frame to all attached clients. */
void lala_syphon_server_publish(void *server);
/* Retire the server (it disappears from other apps' server lists). */
void lala_syphon_server_stop(void *server);

/* ── Discovery ────────────────────────────────────────────────────────────── */

/* JSON array of {"uuid","name","app"} for every visible Syphon server on this
 * Mac, including our own. Caller frees with lala_free_string. */
char *lala_syphon_server_list_json(void);

/* ── Client (receive a Syphon source, e.g. for a Camera cue) ──────────────── */

/* Attach to the server whose UUID appears in lala_syphon_server_list_json. */
void *lala_syphon_client_new(const char *uuid);
/* Attach using a server description dictionary as JSON (private servers). */
void *lala_syphon_client_new_from_json(const char *descriptionJson);
/* YES once at least one frame has arrived. */
int lala_syphon_client_has_frame(void *client);
/* YES while the connection to the server is alive. */
int lala_syphon_client_is_valid(void *client);
/* +1 IOSurfaceRef of the newest frame, or NULL when none has arrived yet. */
IOSurfaceRef lala_syphon_client_surface(void *client);
void lala_syphon_client_stop(void *client);

void lala_free_string(char *s);

/* Run the current thread's run loop briefly, delivering pending distributed
 * notifications (server discovery). The GUI app's main run loop does this
 * continuously; tests and worker threads must pump manually. */
void lala_syphon_pump_runloop(double seconds);

/* Debug: "uuid=<server uuid> clients=<n> directory=<n>" for a server handle. */
char *lala_syphon_debug(void *server);

#ifdef __cplusplus
}
#endif

#endif /* LALA_SYPHON_H */
