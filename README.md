# Cozmo (Windows)

Digital wellbeing + parental controls. Rust workspace, 3 crates:
- `cozmo-core`: plans/pricing/trial, blockers, parental presets, hosts-file site blocking, Buddy skins + physics, storage.
- `cozmo-app` -> `cozmo.exe`: admin CLI and the Windows service (runs as SYSTEM, auto-restarts, standard users cannot stop it).
- `cozmo-buddy` -> `cozmo-buddy.exe` (floating Buddy) and `cozmo-urge.exe` (urge-blocker window).

## Setup (as Administrator, folder with the 3 exes)
```
cozmo install
cozmo child-user <windows-username>     # accounts that get limits; use a separate admin account for parents
cozmo parent child|teen                 # preset: 90/180 min limit, adult sites blocked
cozmo trust <code>                      # trusted person's unlock code
cozmo block-app game.exe                # always killed for the child
cozmo urge-app tiktok.exe               # killed unless the urge challenge was passed (15 min pass)
cozmo block-site example.com
cozmo firebase https://<project>.firebaseio.com <family-id> [database-secret]
```
Pricing (USD/mo, yearly = 10 months): Lite 2.99, Pro 5.99, Max 11.99. Max trial 11.9914 days. Edit `plans.rs`.

Known limits: hosts-file blocking is bypassed by DNS-over-HTTPS in browsers (turn off DoH, or add a DNS filter later);
logging off applies to the console session of listed child accounts only; "watching" detection covers desktop players, not browser video;
billing is not built (`cozmo plan` sets the plan by hand); live wifi feed and AI-written paragraphs are later updates.

## Getting the .exe files from GitHub
1. Push to GitHub. Open the **Actions** tab, click the latest `build` run, and download **cozmo-windows** (contains `cozmo.exe`, `cozmo-buddy.exe`, `cozmo-urge.exe`).
2. For a release, tag it: `git tag v0.1.0 && git push origin v0.1.0`. The exe files are attached to a GitHub Release automatically.

The Windows runner also runs a smoke test: it checks `cozmo status`, installs the service, confirms it exists, then removes it.
Running the blocker for real (logging off a child, the Buddy window) needs an interactive Windows desktop, so test those on a Windows PC or VM after downloading the exe.
