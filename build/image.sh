#!/bin/bash
# Builds the OpenWrt 25.12.6 image for the Cudy WR3000 v1 with the KullaBox UI (official kernel and packages).
set -e
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
SRC="${SRC:-$(cd "$(dirname "$0")/.." && pwd)}"
IB=~/owrt/ib; O=~/owrt/cudyui-img; F=$(mktemp -d)
cp -r "$SRC/files/." "$F/"; mkdir -p "$F/www" "$F/www/kullabox"; cp -r "$SRC/www/kullabox/." "$F/www/"
VER=$(tr -d ' \r\n' < "$SRC/files/etc/kullabox_version")
sed -i -E "s/(href|src)=\"([a-z0-9._-]+\.(css|js))\"/\1=\"\2?v=${VER}\"/g" "$F/www/index.html"
find "$F" -type f \( -name '*.sh' -o -path '*/libexec/*' -o -path '*/uci-defaults/*' -o -name '*.uc' -o -name '*.json' -o -name kullabox_version -o -path '*/init.d/*' -o -name '*.nft' \) -exec sed -i 's/\r$//' {} + -exec chmod 755 {} +
find "$F" -type f -name '*.conf' -exec sed -i 's/\r$//' {} + -exec chmod 644 {} +
# no LuCI: the web server, its ubus bridge, rpcd with the modules KullaBox uses, cgi-io for files, HTTPS
P="-luci -luci-ssl uhttpd uhttpd-mod-ubus rpcd rpcd-mod-file rpcd-mod-iwinfo rpcd-mod-ucode cgi-io px5g-mbedtls libustream-mbedtls wpad-mbedtls -wpad-basic-mbedtls relayd wireguard-tools kmod-wireguard openvpn-mbedtls xl2tpd ppp-mod-pptp ddns-scripts miniupnpd-nftables igmpproxy https-dns-proxy etherwake pptpd zerotier strongswan-minimal opennds 464xlat map ds-lite kmod-nft-bridge sqm-scripts kmod-sched-cake bridger"
rm -rf "$O"; mkdir -p "$O"
make -C "$IB" image PROFILE=cudy_wr3000-v1 PACKAGES="$P" FILES="$F" BIN_DIR="$O" > "$O/build.log" 2>&1 || { tail -20 "$O/build.log"; exit 1; }
rm -rf "$F"; ls -la "$O"/*sysupgrade.bin; sha256sum "$O"/*sysupgrade.bin | cut -c1-16
