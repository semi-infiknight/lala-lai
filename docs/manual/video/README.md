# Video

## Introduction to video

Video playback runs through libmpv into a GPU compositor that owns every output
window. That means:

- hardware-accelerated decode where the driver offers it (H.264/HEVC), software
  fallback otherwise,
- compositing on the GPU — layers, opacity, blend modes, masks and warp — at the
  output's own resolution,
- one render thread per output, so a cue can be shown on several outputs with
  different transforms at once,
- still images (PNG/JPEG/…) and video share the same layer and geometry controls.

## Video cues

A Video cue targets one movie and carries picture and sound together:

- **What** — file, start/end trim, slices, loop and play count, rate,
- **Picture** — geometry (position, scale, rotation, crop), opacity, blend mode,
  colour controls (brightness, contrast, hue, saturation),
- **Sound** — the same routing matrix as an Audio cue, plus EQ inserts,
- **When** — timing and continue mode as usual.

Layers stack inside an output: each cue is a layer with its own opacity and
blend mode, and a Fade animates one of them.

## Camera cues

A Camera cue takes a live source:

- a local capture device (webcam, USB capture, HDMI capture card),
- a **network stream URL** — RTSP, HTTP, MJPEG, UDP, SRT or RTMP through the
  same libavformat path. This is the cross-platform video-input route: IP
  cameras, HDMI encoders, phone-camera apps and NDI→RTSP/SRT bridges all work.

Framing, latency and reconnection are the things to check in the space; a lost
stream raises a health alert and the cue keeps retrying. See
[networked video](#networked-video) for the Syphon/NDI story.

## Text cues

A Text cue renders text as a video layer: type the text in the inspector's Text
tab, pick font, size, colour, alignment and background, and it composites like
any picture — so a clock, a surtitle or a caption can fade and warp with the
rest of the show.

## Blend modes

Every picture layer has a blend mode: normal, add, screen, multiply, overlay,
darken, lighten, difference and the rest. Blend modes are validated offline
(an automated GLSL compile test covers the shader set), so an unsupported mode
fails the build, not the show.

Exercise: [blend two images](../operator-guide/video/README.md).

## Video output

- **Outputs** — create one or more video outputs in **Preferences → Outputs**;
  each has a screen or a floating window, a resolution, a transform, an optional
  mask image and optional split.
- **Editing** — move and resize the output window (it is borderless), or set a
  fixed screen in preferences.
- **Stage monitor** — the dedicated window previews an output up to 1920×1080.
- **Browser stage monitor** — the web remote's Stage tab shows the same frames at
  up to 1280×720 as MJPEG, usable on any phone, tablet or laptop on the
  allowlisted network.
- **Full-screen** — double-click the output window to toggle borderless
  full-screen on its monitor.

## Networked video

QLab offers Syphon (macOS-only) and NDI (SDK-licensed) for inter-app video.
Lala Lai ships the cross-platform routes instead, and says plainly what stays
open:

| Want | Do this |
| --- | --- |
| Send the desk's picture elsewhere | Browser stage monitor (`/stage.mjpeg`), or a Camera cue that plays the desk's own stream, or push RTMP/SRT from a Camera cue |
| Receive a picture from another app | Expose it as RTSP/HTTP/MJPEG/SRT (OBS, NDIHX Camera, most NDI tools and HDMI encoders can) and point a Camera cue at the URL |
| Match Syphon on a Mac | Bridge Syphon to RTSP with a sender that exposes a stream, then use a Camera cue |
| Match NDI without the SDK | NDI→RTSP/SRT bridge, or NDIHX Camera on a phone; the venue sees an ordinary network stream |
| Blackmagic hardware | Most devices expose MJPEG/RTSP over USB or network — that URL is a Camera cue today |

Native Syphon, native NDI and a qualified Blackmagic route remain listed as open
in the [comparison](../operator-guide/license-comparison/README.md) with the
exact thing that unblocks each.

## Fading video and video effects

Fade cues targeting a Video, Image, Camera or Text cue animate:

- **opacity** — the layer's alpha over time,
- **geometry** — position, scale, rotation (animated with a curve),
- **colour controls** — brightness, contrast, hue, saturation, with the same
  curve editor as audio,
- **rate** — playback speed with optional pitch preservation for the soundtrack.

The curve editor dock (opened from the Fade cue) draws and edits the shape.
Exercises: [animate the picture's colour
controls](../operator-guide/video/README.md#animate-the-pictures-color-controls),
[transfer QLab color controls values](../operator-guide/video/README.md#transfer-qlab-color-controls-values),
[put the stage monitor on another display](../operator-guide/video/README.md#put-the-stage-monitor-on-another-display).
