# SA4C Distro — নিজস্ব Bootstrap + `sa` প্যাকেজ ম্যানেজার + signed apt রিপো

এই প্রজেক্ট দিয়ে SA4C-TERMINAL-এর জন্য নিজস্ব package source ও bootstrap বানানো যায়, `pkg`-এর বদলে `sa` কমান্ড দিয়ে।

## কী কী আছে

| অংশ | কাজ |
|---|---|
| `packages/sa-core` | `sa` CLI, `sa-ai` সহকারী, প্রোফাইল, bash completion |
| `packages/sa-keyring` | রিপো যাচাইয়ের GPG পাবলিক কী |
| `packages/sa-editor` | **SAE** — নিজস্ব টার্মিনাল কোড এডিটর (`sae` / `sa edit`), Rust সোর্স সহ। বিস্তারিত: `docs/SAE.md` |
| `scripts/prepare.sh` | termux-packages কে আপনার প্যাকেজ নামে রিব্র্যান্ড করে |
| `scripts/make-repo.sh` | signed apt রিপো বানায় (পুরনো ভার্সন রাখে → rollback) |
| `scripts/generate-bootstraps` (upstream) + `sign-bootstrap.sh` | bootstrap zip + signed manifest |
| `.github/workflows/build.yml` | পুরো বিল্ড ও publish (GitHub Pages বা Cloudflare R2) |
| `site/` | রিপো/ডাউনলোড পেজ |
| `app-integration/` + `docs/` | অ্যাপে verified ডাউনলোড বসানোর কোড ও নির্দেশনা |

## `sa` কমান্ড (৪টি লক্ষ্য)

- **নিজস্ব ecosystem:** `sa doctor`, `sa ask`, `sa profile install python|web|rust|android|ai|net|full`
- **উন্নত package management:** ইনস্টলের আগে প্ল্যান + ডাউনলোড সাইজ, অটো-snapshot, `sa rollback`, `sa lock` (reproducible env), একাধিক mirror ও অটো failover (`sa mirrors fastest`)
- **নিরাপদ ইনস্টল:** apt রিপো GPG-signed; bootstrap manifest ECDSA P-256 দিয়ে signed + SHA-256 যাচাই; `sa verify`
- **ডেভ এনভায়রনমেন্ট:** `sa profile install full` এক কমান্ডে

## ব্যবহার (ম্যানুয়াল কাজ নেই)

এই ফোল্ডারটি `SA4C-TERMINAL-` রিপোর **root-এ unzip করে push** করলেই হয় (নতুন ফাইল: `distro/**` ও `.github/workflows/distro-build.yml`; আগের কোনো ফাইল বদলায় না)।
বাকি সবকিছু অটোমেটিক:

1. `config/sa4c.conf`-এ `APP_PACKAGE=com.sa4c.liton` ও `REPO_URL` আগে থেকেই বসানো আছে।
2. Workflow **Distro build** চালালে (`workflow_dispatch`; UI বা API থেকে) CI নিজেই signing key বানিয়ে রিপোতে commit করে (অস্থায়ী, দেখুন `docs/SECURITY-LATER.md`)।
3. বিল্ড শেষে রিপো ও bootstrap `distro-pub` ব্র্যাঞ্চে প্রকাশ হয়: `https://raw.githubusercontent.com/SA4C2589/SA4C-TERMINAL-/distro-pub/` (কোনো Settings বদলাতে হয় না; রিপো public হতে হবে)।
4. অ্যাপে `docs/APP_INTEGRATION.md` অনুযায়ী `BootstrapVerifier.kt` বসানো (মূল অ্যাপের এজেন্টের কাজ)।

সতর্কতা: `phase=base` বিল্ড কয়েক ঘণ্টা চলে (GitHub Actions-এর ফ্রি কোটা থেকে কাটে), তাই এটি কখনো নিজে থেকে চলে না; শুধু হাতে/API-তে ট্রিগার করলে চলে।

## যা মাথায় রাখতে হবে (সৎ কথা)

- **SAE এডিটর:** ১৮টি অটোমেটেড টেস্ট (টাইপিং, undo, find/replace, regex, multi-cursor, কমেন্ট, লাইন অপারেশন, wrap, বাংলা টেক্সট, সেভ, প্যালেট) পাশ করেছে এবং আসল pty টার্মিনালে খোলা→এডিট→সেভ→বের হওয়া চালিয়ে দেখা হয়েছে। তবে Android/ARM-এ কম্পাইল (termux-packages দিয়ে Rust ক্রস-বিল্ড) আর আসল ফোনের কীবোর্ড/টাচে পরীক্ষা বাকি।
- আমি `sa` CLI, রিপো তৈরি (`make-repo.sh`: আর্কিটেকচার ফিল্টার, ভার্সন prune, GPG সাইন), এবং bootstrap manifest সাইন/যাচাই এখানে চালিয়ে পরীক্ষা করেছি।
- **পরীক্ষা করা যায়নি:** আসল termux-packages Docker বিল্ড ও `generate-bootstraps.sh` চালানো। `prepare.sh` upstream-এর বর্তমান ফাইল কাঠামো ধরে sed করে; upstream বদলালে প্রথম বিল্ডে ছোটখাটো সমন্বয় লাগতে পারে (স্ক্রিপ্ট না মিললে স্পষ্ট এরর দেয়)।
- `distro-pub` ব্র্যাঞ্চে ফাইল প্রতি ৯৫ MB-এর সীমা (git-এর কারণে)। clang/rust/jdk-এর মতো বড় প্যাকেজ হলে `publish=r2` লাগবে (তখন কিছু সেটিং দরকার হবে)।
- **নিরাপত্তা (অস্থায়ী সিদ্ধান্ত):** এখন CI-জেনারেটেড key রিপোতেই commit হয়, তাই signature শুধু ভুলক্রমে নষ্ট হওয়া ফাইল ধরে, আক্রমণকারী ঠেকায় না। পরে শক্ত করার তালিকা `docs/SECURITY-LATER.md`-এ।
- `targetSdk 28` মানে Google Play-তে দেওয়া যাবে না; GitHub Releases/F-Droid ব্যবহার করুন।
- `sa ask` যেকোনো OpenAI-compatible এন্ডপয়েন্টে কাজ করে (`sa ask --setup`), এটি শুধু কমান্ড প্রস্তাব করে, নিজে চালায় না।
