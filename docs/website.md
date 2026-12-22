# The download website on Netlify

The page with the download buttons and the install guide (module 11 in [modules.md](modules.md)). About 10 minutes, once.

## 1. Make a read-only GitHub token

The repository is private, so the website needs a key that can only read it.

1. On GitHub: your picture (top right) › **Settings** › **Developer settings** › **Personal access tokens** › **Fine-grained tokens** › **Generate new token**.
2. Name: `Netlify downloads`. Expiration: 1 year.
3. Repository access: **Only select repositories** › `project-control`.
4. Permissions › Repository permissions › **Contents: Read-only**. Nothing else.
5. **Generate token** and copy it. GitHub shows it only once.

## 2. Connect Netlify

1. On Netlify: **Add new site** › **Import an existing project** › **GitHub** › choose `project-control`.
2. Branch to deploy: `main`. Leave the build settings as they are: `netlify.toml` in the repository fills them in.
3. Before deploying, open **Environment variables** (or later: Site configuration › Environment variables) and add:
   - Key: `GITHUB_TOKEN`, value: the token from step 1.
4. Press **Deploy**. In about a minute the site is live at an address like `something.netlify.app`. You can rename it in Site configuration › Change site name.

## 3. Keep it up to date by itself (recommended)

So a new release appears on the website without you doing anything:

1. On Netlify: Site configuration › **Build & deploy** › **Build hooks** › **Add build hook**. Name: `New release`, branch: `main`. Copy the address it shows.
2. On GitHub: the repository › **Settings** › **Secrets and variables** › **Actions** › **New repository secret**.
   - Name: `NETLIFY_BUILD_HOOK`, secret: the address from step 1.

After that, every release rebuilds the website.

## Docs

The Docs section (`/docs/`) is built from `site/src/docs/*.md`: one short page per task, for people using the app, about what works today. Add a page by writing a new `.md` file there and adding it to `PAGES` in `site/src/lib/docs.ts`.

## Did this help (once)

Each help page ends with **Did this help? Yes / No**. It uses Netlify Forms and sends only the page's name and the answer, when pressed. In Netlify: **Site configuration** › **Forms** › **Enable form detection**, then deploy again. The answers are under **Forms** › `did-this-help`.

## Contact address for the legal pages

The privacy policy and terms show a contact address only when you set one; it is never written in the code.

1. On Netlify: Site configuration › **Environment variables** › **Add a variable**. Key: `CONTACT_EMAIL`, value: the address people should write to (a separate one for the app is wise, not your personal inbox).
2. Deploys › **Trigger deploy** › **Deploy site**.

The pages then show it, and the site gets `/.well-known/security.txt` so people who find a security problem know where to report it.

## Installing it, and offline

Each page's footer has **Install this website** in Chrome and Edge; on an iPhone it says which two taps to use. An installed website keeps every page and picture (about 3 MB) for offline. Pages always come from the network first, and each release replaces the saved copy, so nobody needs to clear anything.

## Check it

- Open the site on the laptop: the orange button says **Download for Windows**, and pressing a key on the drawn phone changes the drawn PC.
- Open it on the phone: **Get the Android app** comes first.
- Press a button: the file downloads.

If the Netlify build fails with "GitHub said 401" or "403", the token is wrong or can't read the repository: repeat step 1.

## Later

- A domain of your own: Netlify › Domain management. About $12 a year; it waits for the name check (brand.md).
- If the repository becomes public, the token isn't needed: the buttons then link straight to GitHub.
