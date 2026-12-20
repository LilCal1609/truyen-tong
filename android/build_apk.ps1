$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$projRoot = Split-Path -Parent $root
$jdkHome = "$env:USERPROFILE\.local\jdk17"
$jdk = "$jdkHome\bin"
$env:JAVA_HOME = $jdkHome
$env:PATH = "$jdk;$env:PATH"
$sdk = "$env:USERPROFILE\.local\android-sdk"
$bt = "$sdk\build-tools\34.0.0"
$androidJar = "$sdk\platforms\android-34\android.jar"

$build = Join-Path $root "build"
New-Item -ItemType Directory -Force -Path "$build\res_flat","$build\gen","$build\obj","$build\dex" | Out-Null

# 1. Compile XML resources with aapt2
& "$bt\aapt2.exe" compile --dir "$root\res" -o "$build\res_flat\res.zip"
& "$bt\aapt2.exe" link `
    -I $androidJar `
    --manifest "$root\AndroidManifest.xml" `
    --java "$build\gen" `
    -o "$build\unsigned.apk" `
    "$build\res_flat\res.zip"

# 2. Compile Java sources (target Java 11 bytecode for d8)
$javaFiles = @(Get-ChildItem -Recurse -Filter "*.java" "$root\src","$build\gen" | ForEach-Object { $_.FullName })
& "$jdk\javac.exe" -encoding UTF-8 --release 11 -classpath $androidJar -d "$build\obj" @javaFiles

# 3. Convert .class -> classes.dex via d8
$classFiles = @(Get-ChildItem -Recurse -Filter "*.class" "$build\obj" | ForEach-Object { $_.FullName })
& "$bt\d8.bat" --min-api 24 --lib $androidJar --output "$build\dex" @classFiles

# 4. Pack classes.dex into APK
Copy-Item -Force "$build\unsigned.apk" "$build\with_dex.apk"
Push-Location "$build\dex"
& "$jdk\jar.exe" uf "$build\with_dex.apk" "classes.dex"
Pop-Location

# 5. Align APK
& "$bt\zipalign.exe" -f 4 "$build\with_dex.apk" "$build\aligned.apk"

# 6. Generate persistent local keystore (once) & sign with apksigner (v1+v2+v3)
$ks = "$env:USERPROFILE\.local\truyentong_release.jks"
if (-not (Test-Path $ks)) {
    & "$jdk\keytool.exe" -genkeypair -v -keystore $ks -storepass truyentong2026 -keypass truyentong2026 `
        -alias truyentong -keyalg RSA -keysize 2048 -validity 10000 `
        -dname "CN=TruyenTong, OU=Studio, O=TruyenTong, L=HCM, S=VN, C=VN"
}

$outApk = Join-Path $projRoot "TruyenTong.apk"
& "$bt\apksigner.bat" sign --ks $ks --ks-key-alias truyentong --ks-pass pass:truyentong2026 --key-pass pass:truyentong2026 `
    --out $outApk "$build\aligned.apk"
& "$bt\apksigner.bat" verify --verbose $outApk
Write-Output "APK_BUILT: $outApk ($((Get-Item $outApk).Length) bytes)"
