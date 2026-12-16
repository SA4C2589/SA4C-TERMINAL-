# SAE — SA Editor (`sae` / `sa edit`)

টার্মিনালের জন্য নিজস্ব কোড এডিটর (Rust, একটাই ছোট বাইনারি)। nano-র সহজতা, vim-এর গতি নয়, বরং VS Code-এর পরিচিত শর্টকাট।

## ফিচার
- **প্রতিটা লাইনের নম্বর** (absolute / relative / off), বর্তমান লাইন হাইলাইট, মাঝখানে লাইনের নম্বর স্পষ্ট
- **Syntax highlighting:** Rust, Python, JS/TS, C/C++, Java, Kotlin, Go, Shell, Make, JSON, TOML, YAML, Markdown, HTML/XML, CSS, SQL
- **৫টি থিম** (sa-dark, sa-light, nord, monokai, solarized-dark) + নিজের থিম (`~/.config/sae/themes/*.theme`)
- **Command palette** (`Ctrl+K`), fuzzy quick-open (`Ctrl+P`), project search (`Alt+G`, `rg` থাকলে সেটা ব্যবহার করে)
- **একাধিক buffer + ট্যাব**, file explorer সাইডবার (`Ctrl+B`), মাউস/টাচ সাপোর্ট
- **Soft wrap** (ফোনের সরু স্ক্রিনে কাজের), indent guides, bracket matching, auto-close pairs, auto-indent
- Undo/redo (গ্রুপ করা), live find, replace all, smart-case, word completion (`Ctrl+N`)
- **Regex সার্চ ও রিপ্লেস** (`Alt+R` দিয়ে টগল; রিপ্লেসমেন্টে `$1`, `$2` ক্যাপচার গ্রুপ; ভুল regex দিলে এরর বার্তা, ক্র্যাশ নয়)
- **Multi-cursor:** `Ctrl+D` (পরের একই শব্দ যোগ), `Alt+L` (সব একই শব্দ), `Ctrl+Alt+↑/↓` (উপরে/নিচে কার্সর)। টাইপ, backspace, delete, enter, tab, paste, copy/cut ও তীর/home/end/শব্দ-চলন সব কার্সরে একসঙ্গে চলে
- Move/duplicate/delete/join/sort lines, comment toggle (`Ctrl+/` বা `Alt+/`), multi-line indent/dedent
- **Git gutter** (যোগ/পরিবর্তন/মোছা লাইনের দাগ) + status bar-এ branch
- `.editorconfig` সাপোর্ট, CRLF/LF সংরক্ষণ, atomic save, disk-এ ফাইল বদলালে অটো-reload / সতর্কতা
- সিস্টেম clipboard (Termux:API থাকলে সেটা, নইলে OSC52), `F5` দিয়ে shell কমান্ড চালিয়ে আউটপুট বাফারে
- সম্পূর্ণ কাস্টমাইজযোগ্য কী-বাইন্ডিং ও সেটিংস: `sae --init-config`, তারপর `~/.config/sae/sae.conf`

## দরকারি কী (সব বদলানো যায়)
| কাজ | কী |
|---|---|
| সেভ / বন্ধ / কুইট | Ctrl+S / Ctrl+W / Ctrl+Q |
| কমান্ড প্যালেট | Ctrl+K (বা F1, Alt+P) |
| ফাইল খোঁজা | Ctrl+P |
| ফাইন্ড / রিপ্লেস / লাইনে যাও | Ctrl+F / Ctrl+R / Ctrl+G |
| সাইডবার | Ctrl+B |
| কমেন্ট টগল | Ctrl+/ (বা Alt+/) |
| পরের একই শব্দে কার্সর / সব একই শব্দে | Ctrl+D / Alt+L |
| কার্সর উপরে-নিচে যোগ | Ctrl+Alt+↑ / Ctrl+Alt+↓ |
| Regex মোড টগল | Alt+R |
| লাইন সরাও / ডুপ্লিকেট / মোছো | Alt+↑↓ / Alt+D / Ctrl+E |
| বাফার বদল | Alt+←→ , Alt+1…9 |

ফোনের কীবোর্ডে Ctrl/Alt নেই: Termux-স্টাইল extra-keys সারির `CTRL`/`ALT` ব্যবহার করুন, অথবা শুধু প্যালেট (`F1`/ট্যাপ করে) থেকে সব কমান্ড চালান। `sae --keys` পুরো তালিকা দেখায়।

## এখনো নেই (সৎ তালিকা)
code folding, split view, LSP/autocomplete popup (শুধু word-completion), minimap, integrated terminal। Regex সার্চ লাইন-ভিত্তিক (একাধিক লাইন জুড়ে প্যাটার্ন চলে না), আর multi-cursor শুধু এক-লাইনের সিলেকশন ও উপরের তালিকার কমান্ডে কাজ করে; অন্য কমান্ড (যেমন কমেন্ট টগল) চালালে বাড়তি কার্সর মুছে যায়। Git gutter সেভ/খোলার সময় রিফ্রেশ হয়, টাইপ করতে করতে নয়।
