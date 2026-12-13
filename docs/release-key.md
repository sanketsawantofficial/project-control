# Our own Android release key (plan 8.8)

Today every phone build is signed with a test key that sits in this public repository, so anyone could sign an app that looks like ours. Before the free beta goes to other people, the builds sign with a key only the owner has. The code is ready: when GitHub has the three secrets below, `builds.yml` signs with them and its log says "Release key: yes"; without them it says "none yet" and uses the test key.

**One thing to know first:** Android only installs an update signed with the same key. The first build with the new key will not install over the test build: uninstall the old app once (the phone is paired again after), and from then on every build installs over the last.

## Make the key (once, about 5 minutes)

On the Windows laptop, with Java installed (Android Studio brings it, or Temurin from adoptium.net):

1. Open PowerShell in a folder that is not inside the project.
2. Run, with a long password of your own in place of `YOUR-PASSWORD`:

   ```
   keytool -genkeypair -v -keystore release.p12 -storetype PKCS12 -alias release -keyalg RSA -keysize 4096 -validity 10000 -storepass YOUR-PASSWORD -keypass YOUR-PASSWORD -dname "CN=Imarjja"
   ```

3. Turn the file into text for GitHub:

   ```
   [Convert]::ToBase64String([IO.File]::ReadAllBytes("release.p12")) | Set-Clipboard
   ```

4. Keep `release.p12` and the password in two safe places (a password manager and a USB stick). If both are lost, the app can never be updated again under the same name.

## Add it to GitHub

On github.com, the repository › Settings › Secrets and variables › Actions › New repository secret, three times:

| Name | Value |
| --- | --- |
| `RELEASE_KEYSTORE_BASE64` | paste (the text from step 3) |
| `RELEASE_KEY_PASSWORD` | the password |
| `RELEASE_KEY_ALIAS` | `release` |

The next build of `main` signs with it. Check the "Phone app" job's log for "Release key: yes".

Never put the key file or the password in the repository, a chat or an issue.
