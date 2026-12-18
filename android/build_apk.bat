@echo off
setlocal enabledelayedexpansion
set "ROOT=%~dp0"
if "%ROOT:~-1%"=="\" set "ROOT=%ROOT:~0,-1%"
for %%I in ("%ROOT%\..") do set "PROJ=%%~fI"

set "JAVA_HOME=%USERPROFILE%\.local\jdk17"
set "PATH=%JAVA_HOME%\bin;%PATH%"
set "SDK=%USERPROFILE%\.local\android-sdk"
set "BT=%SDK%\build-tools\34.0.0"
set "AJAR=%SDK%\platforms\android-34\android.jar"
set "BUILD=%ROOT%\build"

if not exist "%BUILD%\res_flat" mkdir "%BUILD%\res_flat"
if not exist "%BUILD%\gen" mkdir "%BUILD%\gen"
if not exist "%BUILD%\obj" mkdir "%BUILD%\obj"
if not exist "%BUILD%\dex" mkdir "%BUILD%\dex"

echo [1/6] Compiling resources with aapt2...
"%BT%\aapt2.exe" compile --dir "%ROOT%\res" -o "%BUILD%\res_flat\res.zip" || exit /b 1
"%BT%\aapt2.exe" link -I "%AJAR%" --manifest "%ROOT%\AndroidManifest.xml" --java "%BUILD%\gen" -o "%BUILD%\unsigned.apk" "%BUILD%\res_flat\res.zip" || exit /b 1

echo [2/6] Compiling Java sources...
"%JAVA_HOME%\bin\javac.exe" -encoding UTF-8 --release 11 -classpath "%AJAR%" -d "%BUILD%\obj" "%ROOT%\src\com\truyentong\app\MainActivity.java" "%BUILD%\gen\com\truyentong\app\R.java" || exit /b 1

echo [3/6] Converting to classes.dex via d8...
set "CLASSES="
for /r "%BUILD%\obj" %%F in (*.class) do set "CLASSES=!CLASSES! "%%F""
call "%BT%\d8.bat" --min-api 24 --lib "%AJAR%" --output "%BUILD%\dex" %CLASSES% || exit /b 1

echo [4/6] Packing classes.dex into APK...
copy /Y "%BUILD%\unsigned.apk" "%BUILD%\with_dex.apk" >nul || exit /b 1
pushd "%BUILD%\dex"
"%JAVA_HOME%\bin\jar.exe" uf "%BUILD%\with_dex.apk" classes.dex || exit /b 1
popd

echo [5/6] Zipaligning APK...
"%BT%\zipalign.exe" -f 4 "%BUILD%\with_dex.apk" "%BUILD%\aligned.apk" || exit /b 1

echo [6/6] Signing APK (v1+v2+v3)...
set "KS=%USERPROFILE%\.local\truyentong_release.jks"
if not exist "%KS%" (
  "%JAVA_HOME%\bin\keytool.exe" -genkeypair -v -keystore "%KS%" -storepass truyentong2026 -keypass truyentong2026 -alias truyentong -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=TruyenTong, OU=Studio, O=TruyenTong, L=HCM, S=VN, C=VN" || exit /b 1
)
set "OUTAPK=%PROJ%\TruyenTong.apk"
call "%BT%\apksigner.bat" sign --ks "%KS%" --ks-key-alias truyentong --ks-pass pass:truyentong2026 --key-pass pass:truyentong2026 --out "%OUTAPK%" "%BUILD%\aligned.apk" || exit /b 1
call "%BT%\apksigner.bat" verify --verbose "%OUTAPK%" || exit /b 1
echo APK_BUILD_SUCCESS: %OUTAPK%
