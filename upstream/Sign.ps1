#requires -Version 7.3
param([string]$OutDir="$PSScriptRoot/dist",[string]$KeyName='YOLO-Desktop-Release-2026')
$ErrorActionPreference='Stop'
$version=(Get-Content "$PSScriptRoot/VERSION" -Raw).Trim()
$hash=(Get-FileHash "$OutDir/YOLO-Desktop.exe").Hash
$key=[Security.Cryptography.CngKey]::Open($KeyName)
$rsa=[Security.Cryptography.RSACng]::new($key)
try{
 if($rsa.ToXmlString($false) -ne (Get-Content "$PSScriptRoot/launcher/public.xml" -Raw).Trim()){throw 'Unexpected release key'}
 $data=[Text.Encoding]::ASCII.GetBytes("$version $hash")
 $sig=$rsa.SignData($data,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
 "$version $hash $([Convert]::ToBase64String($sig))"|Set-Content "$OutDir/update.txt" -Encoding ascii
}finally{$rsa.Dispose();$key.Dispose()}
