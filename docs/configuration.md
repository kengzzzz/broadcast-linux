# Configuration

Open **broadcast-linux** from your app menu to select devices, change effects and
preview the camera. Click **Apply** to save changes. The window reloads or restarts the
running service as needed. If the service is stopped, changes are saved for its next start.

## Microphone

Select your real microphone on the **Audio** page and click **Apply**. To make
the virtual mic the system default, click **Make it the system default** afterwards.

Use **NVIDIA Broadcast Mic** as the input in your call or recording app. Studio
Voice takes precedence over noise and room echo removal. Combined noise and echo
removal uses the higher of their strengths.

Studio Voice can use a mic profile: Bright, Full or Warm. Pick it under **Studio Voice**.
Profiles need NVIDIA Broadcast 2.3.0 and add about 30 ms of delay.

## Speaker

Turn on **Virtual speaker** on the **Audio** page, choose your real output and click
**Apply**.

Select **NVIDIA Broadcast Speaker** as your call app's output. Processing is mono
and tuned for speech. Keep music and games on your real output.

## Camera

Choose the real webcam on the **Video** page, and the capture size in the menu under
the preview. Apply changes before turning on the preview. If the virtual camera isn't
ready, the page shows what is missing and how to fix it. Apps see the virtual camera as
**Broadcast Camera**.

Apps that use the camera while you change its size keep the old size, with a black
picture, until they close the camera. Then it switches to the new size.

Use one background effect at a time: replacement image, blur or removal. Removal
fills the background with black because the virtual camera has no transparency.
Replacement images support `~/` paths and are scaled to fill the frame.

With all camera effects off, the webcam passes through. With all mic effects off,
the microphone passes through.

**Super Resolution** captures the webcam smaller, for example 1280 × 720 for
1920 × 1080, and upscales it with AI. Pick the output size in the menu under the
preview. **Quality** looks best, **Performance** uses less GPU. It needs an RTX 30 series
or newer and the driver's `_nvngx.dll`, in `nvidia/wine` beside `libGLX_nvidia.so.0`.

**Frame Generation** captures at the frame rate divided by the multiplier and makes the
frames in between with AI, so 60 fps at 2× captures 30 fps. The frame rate must divide
by the multiplier. Each made frame adds one output frame of delay, about 17 ms at 60 fps.
It needs an RTX 40 series or newer.

Both run after the other effects. **System check** on the **Settings** page says under
`rtx video` whether they can run.

## GPU load

A bar at the bottom of the window shows the effects' time per frame against the time
between frames, for example 27 of 33 ms (81%). Over 100%, the camera drops frames or the
audio falls behind. The camera's frame rate is shown against the one set. It is lower when
the webcam can't deliver it. "Whole GPU" is how busy the GPU was, including games and the
desktop. Light loads run at a lower clock, so they read higher.

## Several GPUs

With more than one NVIDIA GPU, **Settings** has a **Run effects on** list. Automatic
uses the first supported GPU. All effects run on the chosen GPU.

Setup installs NVIDIA's files for one GPU generation. After picking a GPU of another
generation, click **Apply**, then **Download and install**. If the configured GPU is
missing, the effects use the automatic one and **System check** warns.

## File Processor

The **Files** page runs the effects on video and audio files, like NVIDIA's File
Processor on Windows. Add files, turn on effects, pick the output folder and click
**Process**. Its settings aren't saved. Dropping files on the window only works on X11.

It needs `ffmpeg`. The live effects keep running but share the GPU, so they may slow
down meanwhile.

- New files go beside the original, or in the output folder, named `NAME-broadcast`.
  Existing files are never replaced.
- Video effects make H.264 MP4 with AAC audio (libx264, else NVENC, else OpenH264).
- Audio effects alone copy the video. MP4 and MOV keep their format, others become MKV.
- Only the first audio track is kept. Other audio tracks and subtitles are left out.
- WAV and FLAC stay WAV and FLAC, other audio becomes M4A. Audio comes out at 48 kHz,
  with more than two channels mixed to stereo.

## Updates

After you update the package, the window shows **Restart the service** while the old
version is still running. If NVIDIA's files or DXVK have an update, **Settings** shows a
button for it. Your effects keep working on the older files until then.

## Config file

Every option is in the window. The rarely needed ones, for example the webcam format and
the device names, are under **Advanced** on the **Audio** and **Video** pages.

You can also edit the file by hand. It is `~/.config/broadcast-linux/config.toml`, or
`$XDG_CONFIG_HOME/broadcast-linux/config.toml` when `XDG_CONFIG_HOME` is set. If you
don't have one yet, change any setting in the window and click **Apply**. The window
keeps your comments when it edits the file.

[The example config](../packaging/config.toml) lists every option, allowed values
and defaults. Omitted settings use their defaults: mic noise removal on, speaker
disabled, camera enabled with effects off.

After editing the file, open **Settings** and click **Restart** under **Service**.

NVIDIA's files and the Wine prefix are in `~/.local/share/broadcast-linux/`, or under
`$XDG_DATA_HOME` when it is set.
