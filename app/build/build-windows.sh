# Builds KullaBox (kullabox.exe) for Windows in WSL: Rust target x86_64-pc-windows-gnu + MinGW-w64 from the Ubuntu
# packages, unpacked (no sudo) into ~/owrt/mingw/root (apt-get download gcc-mingw-w64-x86-64-posix gcc-mingw-w64-base
# gcc-mingw-w64-x86-64-posix-runtime binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev mingw-w64-common; dpkg -x).
export PATH=$HOME/owrt/mingw/root/usr/bin:$HOME/.cargo/bin:$PATH
M=$HOME/owrt/mingw
mkdir -p $M/bin
cat > $M/bin/x86_64-w64-mingw32-gcc <<'G'
#!/bin/sh
exec $HOME/owrt/mingw/root/usr/bin/x86_64-w64-mingw32-gcc-posix "$@"
G
chmod 755 $M/bin/x86_64-w64-mingw32-gcc
# windres (for the program's icon, build.rs) with the same compiler as its preprocessor
cat > $M/bin/windres <<'G'
#!/bin/sh
M=$HOME/owrt/mingw
exec $M/root/usr/bin/x86_64-w64-mingw32-windres --preprocessor=$M/bin/x86_64-w64-mingw32-gcc --preprocessor-arg=-E --preprocessor-arg=-xc-header --preprocessor-arg=-DRC_INVOKED "$@"
G
chmod 755 $M/bin/windres
export WINDRES=$M/bin/windres
W=${W:-/mnt/c/Users/Diar/Documents/KullaOS/cudyui/app}
mkdir -p ~/kullabox-cudy && cp -r $W/src $W/Cargo.toml $W/build.rs $W/assets ~/kullabox-cudy/ && cd ~/kullabox-cudy && find src build.rs assets/kullabox.rc -type f -exec sed -i 's/\r$//' {} +
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$M/bin/x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=$M/bin/x86_64-w64-mingw32-gcc AR_x86_64_pc_windows_gnu=$M/root/usr/bin/x86_64-w64-mingw32-ar
cargo build --release --offline --target x86_64-pc-windows-gnu 2>&1 | grep -E "^(error|warning)|-->|Finished|no icon" | head -40
cp target/x86_64-pc-windows-gnu/release/kullabox.exe $W/KullaBox-new.exe && ls -la $W/KullaBox-new.exe
