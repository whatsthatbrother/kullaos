#!/bin/bash
# Builds the OpenWrt 25.12.6 image for the Cudy WR3000 v1 with the KullaBox UI (official kernel and packages).
set -e
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
SRC="$(cd "$(dirname "$0")/.." && pwd)"
IB=~/owrt/ib; O=~/owrt/cudyui-img; F=$(mktemp -d)
cp -r "$SRC/files/." "$F/"; mkdir -p "$F/www/kullabox"; cp -r "$SRC/www/kullabox/." "$F/www/kullabox/"
find "$F" -type f \( -name '*.sh' -o -path '*/libexec/*' -o -path '*/uci-defaults/*' \) -exec sed -i 's/\r$//' {} + -exec chmod 755 {} +
P="luci luci-ssl wpad-mbedtls -wpad-basic-mbedtls relayd luci-proto-relay wireguard-tools kmod-wireguard luci-proto-wireguard openvpn-mbedtls xl2tpd ppp-mod-pptp ddns-scripts miniupnpd-nftables igmpproxy https-dns-proxy etherwake"
rm -rf "$O"; mkdir -p "$O"
make -C "$IB" image PROFILE=cudy_wr3000-v1 PACKAGES="$P" FILES="$F" BIN_DIR="$O" > "$O/build.log" 2>&1 || { tail -20 "$O/build.log"; exit 1; }
rm -rf "$F"; ls -la "$O"/*sysupgrade.bin; sha256sum "$O"/*sysupgrade.bin | cut -c1-16
