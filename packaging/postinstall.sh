#!/bin/sh
# dpkg passes "configure" and the old version (empty on a first install); rpm passes
# 1 on install and 2 on upgrade.
case "$1" in
    configure) [ -z "$2" ] && fresh=1 ;;
    1) fresh=1 ;;
    2) ;;
    *) exit 0 ;;
esac

# Without a reboot, modules-load.d only applies next boot.
modprobe v4l2loopback 2>/dev/null || true

if [ -z "${fresh:-}" ]; then
    cat <<'MSG'
broadcast-linux: open "broadcast-linux" and click "Restart the service" to use the new
version. If its Settings page offers an update of NVIDIA's files or DXVK, you can install
it there. Your effects keep working on the older files until then.
MSG
    exit 0
fi
cat <<'MSG'
broadcast-linux: open "broadcast-linux" from your app menu. On its Settings page, click
"Download and install" to get NVIDIA's files, then "Start" to run the service.
For the camera, install v4l2loopback if your kernel lacks it (Debian/Ubuntu:
v4l2loopback-dkms, Fedora: akmod-v4l2loopback from RPM Fusion). The Video page shows
what else is missing.
MSG
