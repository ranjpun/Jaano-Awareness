# Putting Jaano Awareness in the app stores

Everything that can be prepared is in this repository: the native projects (`apps/`), the build
(`.github/workflows/apps.yml`), the store text and privacy answers (`store/listing.md`), screenshots
(`store/screens/`), the feature graphic and the privacy policy (`privacy.html`, live at
https://ranjpun.github.io/Jaano-Awareness/privacy.html).

What only the owner can do: open the developer accounts (identity checks, agreements, fees) and press
Submit. Facts below were checked against each store's own documentation in December 2026.

| Platform | How people get it | Account | Cost |
|---|---|---|---|
| Any browser (Windows, macOS, Linux, ChromeOS, Android, iOS) | The website, installable as an app | none | free |
| Android | Google Play (`apps/android`) | Google Play Console | US$25 once |
| iPhone, iPad, and Apple-silicon Macs | App Store (`apps/ios`) | Apple Developer Program | US$99 a year |
| Windows | Microsoft Store (PWA package) | Partner Center, individual | free |

## 1. Every platform, today: install from the browser

The site is a complete installable web app (manifest, offline service worker, icons, shortcuts):
- **Android, Windows, Linux, ChromeOS (Chrome or Edge):** "Install app" in the footer, or the install icon in the address bar.
- **iPhone and iPad (Safari):** Share → Add to Home Screen.
- **Mac (Safari 17+):** File → Add to Dock. (Chrome and Edge on Mac: the install icon.)

## 2. Google Play (Android)

1. Create the account at https://play.google.com/console (personal or organization). **New personal accounts must run a closed test with at least 12 testers, opted in for 14 days in a row, before production** (Google Play Console Help, "App testing requirements for new personal developer accounts"). Organization accounts are exempt but need a D-U-N-S number. Personal accounts also have to verify access to an Android phone with the Play Console app.
2. Make your upload key once, on your Mac, and keep it safe (lose it and you can't update the app without asking Google to reset it):
   ```sh
   keytool -genkeypair -v -keystore jaano-upload.jks -alias jaano -keyalg RSA -keysize 4096 -validity 10000
   base64 -i jaano-upload.jks | pbcopy        # copies it for the next step
   ```
3. In GitHub → repository Settings → Secrets and variables → Actions, add: `ANDROID_KEYSTORE_BASE64` (paste), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` (`jaano`), `ANDROID_KEY_PASSWORD`.
4. Run **Actions → Native apps → Run workflow**. Download the `android` artifact: `app-release.aab` is signed with your upload key; `app-debug.apk` can be installed straight onto a phone to try it.
5. In Play Console: create the app "Jaano Awareness", turn on **Play App Signing**, upload the `.aab` to **Closed testing**, fill in the store listing, content rating, data safety and privacy policy from `store/listing.md`, add your 12+ testers, and after 14 days apply for production.

App id: `io.github.ranjpun.jaano` (can't be changed after the first upload).

## 3. App Store (iPhone, iPad, Mac)

Apple doesn't accept websites in wrappers (guideline 4.2, Minimum Functionality). This app is a native app that **bundles the whole reference so it works offline**, scans barcodes with the native **Google ML Kit scanner**, uses the native **share sheet** and **haptics**, and handles the camera, photos and location through iOS permissions. Point these out in the review notes.

1. Join the Apple Developer Program at https://developer.apple.com/programs/ (US$99 a year).
2. On your Mac, with Xcode installed:
   ```sh
   git pull                       # in your Jaano-Awareness folder
   cd apps && npm ci              # needs Node 24 or newer
   # get the built site: download the "dist" artifact from the latest "Native apps" run and unzip it
   # into ../dist, or build it: (cd .. && cargo run -p jaano-build -- site)
   npx cap sync ios
   npx cap open ios               # opens Xcode
   ```
3. In Xcode: select the **App** target → Signing & Capabilities → choose your Team (automatic signing). Set Version (e.g. 1.0.0) and Build.
4. Product → Archive → Distribute App → **App Store Connect** → Upload.
5. In https://appstoreconnect.apple.com: create the app (bundle id `io.github.ranjpun.jaano`), paste the listing and privacy answers from `store/listing.md`, add the screenshots from `store/screens/`, keep **iPhone and iPad Apps on Apple Silicon Macs** available (Pricing and Availability), and submit for review.

Review notes to paste: *"Jaano Awareness checks whether foods and medicines are vegan, vegetarian or non-vegetarian. It works fully offline from a bundled reference of 1,100+ ingredients. Native features: barcode scanning (ML Kit), camera and photo reading of ingredient lists on the device, the iOS share sheet, haptics. No account is needed. Try: tap Scan, or type 'gelatin' in the search box."*

## 4. Microsoft Store (Windows)

1. Create a free individual account at https://storedeveloper.microsoft.com ("Get started for free"; ID check).
2. In Partner Center, reserve the name "Jaano Awareness".
3. Go to https://www.pwabuilder.com, enter `https://ranjpun.github.io/Jaano-Awareness/`, choose **Package for stores → Windows**, paste the publisher details from Partner Center, and download the package.
4. Upload the `.msixbundle` in Partner Center, paste the listing from `store/listing.md`, add the `wide-*.png` screenshots, and submit. The Store app loads the live site, so it updates itself whenever the site does.

## 5. Updates afterwards

- **The website and the Windows app** update on every push to `main` (GitHub Pages).
- **New community products and the update notice** reach the iOS and Android apps without a store release: the apps read `data/community-products.json` and `version.json` from the live site, and show "a newer version is out" when the site is newer than the build.
- **New app builds:** every push to `main` builds a fresh signed `.aab` and checks the iOS project compiles (Actions → Native apps). Upload a new build when the engine or design changes.
- **Weekly data refresh** (Actions → Weekly data refresh, Mondays): fetches the latest Open Food Facts additives data, rebuilds the Verified Index, runs every test, checks every cited source link, and opens an issue with a branch to review. The monthly cheese-rennet task re-checks the cheese sources.
