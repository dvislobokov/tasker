@echo off
setlocal
pushd "%~dp0.." || exit /b 1
set "ARCH=x86_64"
if /I "%PROCESSOR_ARCHITECTURE%"=="ARM64" set "ARCH=aarch64"
set "NAME=Tasker-Windows-%ARCH%"
set "OUT=dist\%NAME%"
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=target"
cargo +stable-%ARCH%-pc-windows-msvc build --release --locked --bin tasker || goto failed
python scripts\stage-package.py "%OUT%" --windows-exe "%CARGO_TARGET_DIR%\release\tasker.exe" || goto failed
rem Name both files explicitly. Older staging directories may still contain documentation.
"%SystemRoot%\System32\tar.exe" --format zip -cf "dist\%NAME%.zip" -C "dist" "%NAME%/Tasker.exe" "%NAME%/THIRD-PARTY-NOTICES.txt" || goto failed
echo %OUT%\Tasker.exe
echo dist\%NAME%.zip
popd
exit /b 0

:failed
popd
exit /b 1
