#!/bin/sh
set -e
if [ "$1" = "0" ]; then
    rm -f /etc/modprobe.d/plugcam.conf /etc/modules-load.d/plugcam.conf
fi
