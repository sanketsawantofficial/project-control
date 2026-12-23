# Our own Android release key (plan 8.8)

Every phone app made so far is signed with a test key that sits in this public repository. Anyone could sign a fake KreZ Control with it, and phones would take it as an update. Your own key stops that. Make it **before the first tester installs the app**: changing keys later makes every tester uninstall.

Only you make the key and only you hold it. Never paste the key, its text or its password in a chat, an email, an issue or a file in this repository. Nobody who helps with the app needs them, Claude included.

It takes about 10 minutes on the Windows laptop. It's free, and there is nothing to install.

## 1. Make the key

1. Press Start, type `PowerShell` and open **Windows PowerShell**.
2. Copy this whole block, paste it in, and press Enter. If Windows warns about pasting several lines, choose **Paste anyway**.

   ```powershell
   & {
     $ErrorActionPreference = "Stop"
     $folder = "$env:USERPROFILE\KreZ key"
     $file = "$folder\release.p12"
     if (Test-Path $file) { Write-Host "You already have a key: $file. Keep it."; return }
     do {
       $one = Read-Host "Choose a password: 16 or more letters and numbers" -AsSecureString
       $two = Read-Host "Type it again" -AsSecureString
       $word = [Net.NetworkCredential]::new("", $one).Password
       $good = $word -cmatch '^[A-Za-z0-9]{16,}$' -and $word -ceq [Net.NetworkCredential]::new("", $two).Password
       if (-not $good) { Write-Host "Too short, not only letters and numbers, or not the same twice. Try again." }
     } until ($good)
     New-Item -ItemType Directory -Force $folder | Out-Null
     $key = New-SelfSignedCertificate -Subject "CN=Imarjja" -KeyAlgorithm RSA -KeyLength 4096 -HashAlgorithm SHA256 -KeyExportPolicy Exportable -NotAfter (Get-Date).AddYears(30) -CertStoreLocation Cert:\CurrentUser\My
     Export-PfxCertificate -Cert $key -FilePath $file -Password $one | Out-Null
     Remove-Item "Cert:\CurrentUser\My\$($key.Thumbprint)" -DeleteKey
     Write-Host "Done. Your key is $file"
     explorer $folder
   }
   ```

3. Choose a password of 16 or more letters and numbers, and type it twice. Nothing shows while you type. The folder with your key, `release.p12`, opens when it's done.

## 2. Back it up

1. Copy `release.p12` to a USB stick, and to one more place that isn't the laptop.
2. Save the password in your password manager, or write it on paper. Keep it apart from the file.

Lose both and the app on people's phones can never be updated again: everyone would have to uninstall it.

## 3. Give it to GitHub

GitHub signs each new version with it. Secrets there can be replaced but never read back.

1. In the same PowerShell window, copy the key as text:

   ```powershell
   [Convert]::ToBase64String([IO.File]::ReadAllBytes("$env:USERPROFILE\KreZ key\release.p12")) | Set-Clipboard
   ```

2. On GitHub, open the repository, then **Settings › Secrets and variables › Actions**, and press **New repository secret**. Name: `RELEASE_KEYSTORE_BASE64`. Click in the Secret box, press Ctrl+V, then **Add secret**.
3. Press **New repository secret** again. Name: `RELEASE_KEY_PASSWORD`. Secret: the password.
4. Back in PowerShell, empty the clipboard:

   ```powershell
   Set-Clipboard " "
   ```

5. Tell Claude "the key is in GitHub". Don't send the key or the password.

## What happens next

1. Claude runs **Builds** on `develop`, which publishes nothing. Its "Phone app" job says "Release key: yes" and prints the key's fingerprint. If the password or the copy is wrong, it says which one.
2. The fingerprint is public. It goes into `product.toml` as `ANDROID_CERT`. From then on a build with another key, or with no key, stops instead of giving people an app that won't update.
3. The next release, 1.0.0-beta.12 if nothing else comes first, is the first one with your key. Invite testers after that release, not before. Its changelog says, under Improved: "Phone: signed with our own key. Uninstall the old app once, install this one and pair again; your decks are on the PC and stay."

## Phones that already have the app

Android only updates an app with one signed by the same key. On a phone with 1.0.0-beta.11 or older, the first app with your key won't install, and Android says something like "App not installed". Do this once:

1. Uninstall KreZ Control on the phone.
2. Install the new one from the website.
3. Pair it again: **Phones › Add a phone** on the PC.

Your decks live on the PC, so they stay. Settings made on the phone itself start fresh. The watch app has the same key, so it needs the same once. Every version after that installs over the last one.

## Google Play

Play App Signing doesn't change these steps. For a new app Google makes a key of its own unless you give it yours ([Google's page](https://support.google.com/googleplay/android-developer/answer/9842756)). Give it yours, before the first upload to a test:

- **With your key**, the app from Google Play and the one from the website are the same app to a phone, so either one updates the other.
- **With Google's key**, everyone who has the website's app would have to uninstall it to get the one from Google Play.

The steps are in [stores/google-play.md](stores/google-play.md). From 2027 Google also wants developers to prove which key is theirs for apps outside Google Play ([Google's page](https://developer.android.com/developer-verification/guides)). The test key can't prove that, because everyone has it.

## If something goes wrong

- **Password forgotten, before the first release with the key:** delete the `KreZ key` folder and start again.
- **Password or file lost, after that release:** there is no way back, so keep the two backups. GitHub goes on signing with the copy it has, but it never gives that copy back.
- **Someone else got the key:** tell Claude at once that the key leaked, without sending it. The old key stops being used and everyone reinstalls once.
