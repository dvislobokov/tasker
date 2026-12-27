@echo off
setlocal
pushd "%~dp0.." || exit /b 1
set "ARCH=x86_64"
if /I "%PROCESSOR_ARCHITECTURE%"=="ARM64" set "ARCH=aarch64"
set "NAME=Tasker-Windows-%ARCH%"
set "OUT=dist\%NAME%"
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=target"
cargo +stable-%ARCH%-pc-windows-msvc build --release --locked --bin tasker || goto failed
if not exist "%OUT%\licenses" mkdir "%OUT%\licenses" || goto failed
copy /Y "%CARGO_TARGET_DIR%\release\tasker.exe" "%OUT%\Tasker.exe" >nul || goto failed
copy /Y "README.md" "%OUT%\" >nul || goto failed
copy /Y "docs\guide.ru.md" "%OUT%\" >nul || goto failed
copy /Y "assets\licenses\*.txt" "%OUT%\licenses\" >nul || goto failed
copy /Y "vendor\gpui\LICENSE-APACHE" "%OUT%\licenses\gpui-APACHE.txt" >nul || goto failed
copy /Y "vendor\gpui\TASKER.md" "%OUT%\licenses\gpui-changes.md" >nul || goto failed
"%SystemRoot%\System32\tar.exe" --format zip -cf "dist\%NAME%.zip" -C "dist" "%NAME%" || goto failed
echo %OUT%\Tasker.exe
echo dist\%NAME%.zip
popd
exit /b 0

:failed
popd
exit /b 1
