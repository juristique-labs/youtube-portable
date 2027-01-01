# Windows x64, PowerShell 7. Use a private staging directory outside the sources.
param(
    [Parameter(Mandatory)][string]$Staging,
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$NSIS,
    [Parameter(Mandatory)][string]$Tools,
    [string]$SigningThumbprint,
    [string]$TimestampUrl
)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$version=([regex]::Match([IO.File]::ReadAllText("$root\Cargo.toml"),'(?m)^version = "(\d+\.\d+\.\d+)"')).Groups[1].Value
if(!$version){throw 'Cargo version'}
$base="YouTube-Portable-$version"
$payload=Join-Path $Staging 'payload'
if(Test-Path -LiteralPath $Staging){throw "Staging directory already exists"}
New-Item $payload -ItemType Directory -Force | Out-Null
Copy-Item -LiteralPath $Binary -Destination "$payload\YouTube-Portable.exe"
Copy-Item -LiteralPath "$root\components.json" $payload
New-Item "$payload\licences" -ItemType Directory | Out-Null
Copy-Item "$root\licences\COMPOSANTS.md","$root\licences\SOURCES.md","$root\licences\RUST-DEPENDENCIES.txt" "$payload\licences"
Copy-Item "$root\licences\runtime" "$payload\licences" -Recurse
Copy-Item "$root\licences\fonts" "$payload\licences" -Recurse
Copy-Item "$root\NOTICE","$root\LICENSE","$root\README.md","$root\README.fr.md","$root\README.es.md","$root\README.zh-CN.md" $payload
Copy-Item "$root\packaging\START.txt" $payload
Copy-Item "$NSIS\COPYING" "$payload\licences\NSIS-COPYING.txt"
# Never include a user's entire tools folder. Only the four qualified binaries.
Copy-Item "$root\licences\tiers" "$payload\licences" -Recurse
$catalog=(Get-Content "$payload\components.json" -Raw | ConvertFrom-Json)
$expected=@('yt-dlp.exe','ffmpeg.exe','ffprobe.exe','deno.exe')
if($catalog.version -ne $version -or $catalog.components.Count -ne 4 -or
   (Compare-Object $expected $catalog.components.file -CaseSensitive)){throw 'Invalid tool catalogue'}
New-Item "$payload\outils" -ItemType Directory | Out-Null
foreach($tool in $catalog.components){
 $path=Join-Path $Tools $tool.file
 $item=Get-Item -LiteralPath $path
 if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -ne $tool.bytes){throw $path}
 Copy-Item -LiteralPath $path -Destination "$payload\outils"
}
function SignProduct([string]$path){
 if(!$SigningThumbprint){return}
 if($SigningThumbprint -notmatch '^[0-9a-fA-F]{40}$' -or $TimestampUrl -notmatch '^https://'){throw 'Signing parameters'}
 & signtool.exe sign /sha1 $SigningThumbprint /fd SHA256 /tr $TimestampUrl /td SHA256 $path
 if($LASTEXITCODE -or (Get-AuthenticodeSignature $path).Status -ne 'Valid'){throw 'Signature'}
}
SignProduct "$payload\YouTube-Portable.exe"
function CheckPayload([string]$name,[IO.Stream]$stream){
 if($name.StartsWith('outils/')){
    $entry=$catalog.components | Where-Object { "outils/$($_.file)" -ceq $name }
    if(!$entry -or $stream.Length -ne $entry.bytes -or
       [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)) -ne $entry.exe_sha256){throw "Unverified tool: $name"}
    return
 }
 if($name -notmatch '^(YouTube-Portable\.exe|START\.txt|components\.json|LICENSE|NOTICE|README(?:\.(?:fr|es|zh-CN))?\.md|licences/[a-zA-Z0-9._/-]+\.(?:md|txt|otf))$' -or $name.Contains('..')){throw "Unexpected file: $name"}
 $x=$stream.ReadByte()
 $y=$stream.ReadByte()
 if($x -eq 77 -and $y -eq 90 -and $name -ne 'YouTube-Portable.exe'){throw "Unexpected PE: $name"}
 if($name -eq 'YouTube-Portable.exe' -and ($x -ne 77 -or $y -ne 90)){throw 'Invalid application'}
}
foreach($file in Get-ChildItem -LiteralPath $payload -Recurse -Force -File){
 $stream=$file.OpenRead()
 try{CheckPayload ([IO.Path]::GetRelativePath($payload,$file.FullName).Replace('\','/')) $stream}finally{$stream.Dispose()}
}
$remove=foreach($f in Get-ChildItem $payload -File -Recurse -Force){
 $relative=[IO.Path]::GetRelativePath($payload,$f.FullName)
 if($relative -notmatch '^[A-Za-z0-9._\\-]+$'){throw $relative}
 'Delete "$INSTDIR\'+$relative+'"'
}
$remove+=foreach($d in Get-ChildItem $payload -Directory -Recurse | Sort-Object {$_.FullName.Length} -Descending){
 'RMDir "$INSTDIR\'+[IO.Path]::GetRelativePath($payload,$d.FullName)+'"'
}
[IO.File]::WriteAllLines("$Staging\remove-files.nsh",[string[]]$remove)
# One allow-list for deployment and cleanup. Settings are created only when absent.
$names=@(Get-ChildItem -LiteralPath $payload -Recurse -Force -File | ForEach-Object {
 [IO.Path]::GetRelativePath($payload,$_.FullName)
} | Sort-Object)
$names+=@('download.ico','Uninstall.exe')
$subdirs=@(Get-ChildItem -LiteralPath $payload -Directory -Recurse | ForEach-Object {
 [IO.Path]::GetRelativePath($payload,$_.FullName)
} | Sort-Object Length)
$deploy=@(foreach($dir in $subdirs){'!insertmacro SafeDirectory "' + $dir + '"'})
$deploy+=foreach($name in $names){'!insertmacro Publish "' + $name + '"'}
$cleanup=foreach($side in 'new','old'){
 foreach($f in $names+'preferences.json'){
  'Delete "$Txn\'+$side+'\'+$f+'"'
 }
 foreach($dir in $subdirs | Sort-Object Length -Descending){
  'RMDir "$Txn\'+$side+'\'+$dir+'"'
 }
}
[IO.File]::WriteAllLines("$Staging\publish.nsh",[string[]]$deploy)
[IO.File]::WriteAllLines("$Staging\cleanup.nsh",[string[]]$cleanup)
Copy-Item "$root\packaging\windows.nsi","$root\packaging\download.ico" $Staging
Push-Location $Staging
try{
 & "$NSIS\makensis.exe" /INPUTCHARSET UTF8 /V2 "/DVERSION=$version" "/DARTIFACT=$base" windows.nsi
 if($LASTEXITCODE){throw 'NSIS'}
 SignProduct "$Staging\$base-Setup-x64.exe"
 [IO.Compression.ZipFile]::CreateFromDirectory($payload,"$Staging\$base-Portable-x64.zip",[IO.Compression.CompressionLevel]::Optimal,$false)
 Get-FileHash "$Staging\$base*"
}finally{Pop-Location}
