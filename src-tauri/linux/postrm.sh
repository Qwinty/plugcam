#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    rm -f /etc/modprobe.d/plugcam.conf /etc/modules-load.d/plugcam.conf
fi
