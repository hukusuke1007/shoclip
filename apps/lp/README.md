# ShoClip の公式サイト

ダウンロードページとプライバシーポリシーです。公開先は <https://shoclip.pages.dev> です。

リポジトリのルートで実行します。

```sh
pnpm lp                          # 開発用サーバー。http://localhost:1432/ja/
pnpm --filter lp build           # dist に書き出す
pnpm --filter lp e2e             # 書き出したものを、WebKit と Chrome で確かめる
pnpm --filter lp preview         # 書き出したものを、公開したときと同じ動きで開く
```

## しくみ

書き出すときに、`src/pages` の部品から9言語の HTML を作ります。トップページは、ブラウザーでも同じ部品を動かします（`src/main.tsx`）。JavaScript が動かなくても、読めてダウンロードできます。

| 場所 | 置くもの |
| --- | --- |
| `src/**/*.html` | ページの場所と、そこで読む CSS と JavaScript。中身は `src/pages` から入る |
| `src/pages` | HTML を作る部品と、プライバシーポリシーの文面。ブラウザーには送らない |
| `src/parts` | トップページの部品 |
| `src/films` | 動く絵。部品は、アプリの使い方（`apps/desktop/src/tutorial/stage`）のものを使う |
| `src/copy` | 9言語の文。アプリの画面と同じ言葉は、アプリの `locales` から使う |
| `src/effects` | 見えている間だけ進む時計。React の effect はここだけで使う |
| `src/site.ts` | サイト、リポジトリ、ダウンロードの URL |
| `functions/index.ts` | `/` に来た人を、ブラウザーの言語のページに送る |
| `public` | そのままの名前で配るファイル |

- 絵は時刻だけから決まります。見えている間だけ動き、OS の「視差効果を減らす」がオンなら、止めた1枚を見せます。
- 見出しの `|` で改行します。改行する所には「、」を付けません。
- 明るさは、描く前に `public/look.js` が決めます。選ぶまでは OS に合わせます。
- プライバシーポリシーを変えたら、`src/pages/Privacy.tsx` の日付も直します。
- 登録のコマンド（`src/parts/agents.tsx`）は、アプリの設定に出るものと揃えます。
- SNS 用の画像（`public/og`）は `src/pages/Share.tsx` から作ります。見出しか先頭の絵を変えたら、`pnpm --filter lp og` で作り直します。文字をアプリに合わせるため、macOS の Google Chrome を使います。
- README の動く絵（`docs/images`）も、ここの絵から作ります（`src/pages/Frames.tsx`）。絵を変えたら、`pnpm --filter lp readme` で作り直します。
- キーとコマンドは、見ている人の OS に合わせます（`src/os.ts`）。書き出した HTML には、macOS のものが入ります。

エージェントのアイコンは、それぞれの提供元の商標です。Grok のものは [lobehub/icons](https://github.com/lobehub/lobe-icons)（MIT）から作りました。ダウンロードのボタンの Apple のロゴは Apple の商標で、Linux の Tux は [Simple Icons](https://github.com/simple-icons/simple-icons)（CC0）のものです。

## 計測

- 訪問は、Cloudflare Web Analytics で数えます（`src/visits.ts`）。Cloudflare の画面の「Web 分析」で見ます。`shoclip.pages.dev` のほかでは数えません。
- ダウンロードの数は、GitHub がリリースのファイルごとに数えているものを `pnpm --filter lp downloads` で見ます。合計だけで、日や言語ごとの数はありません。データベースが要るため、サイトのボタンが押された回数は数えません（2026-12-31 に決めた）。

数えるものを変えたら、プライバシーポリシーも直します。

## 検索と AI

- 題名と説明は `src/copy/` の `tagline` と `about` です。探す人が打つ言葉（スクリーンショット、画面録画）と、「ShoClip は〜のアプリです」と言い切る文を入れています。検索の結果と、AI の答えに使われます。
- `public/llms.txt` は、AI エージェントに渡す案内です（英語だけ）。対応する OS やエージェント、できることを変えたら直します。
- Google Search Console に登録しています。`src/site.ts` の `SEARCH_CONSOLE` を消すと、検索の記録を見られなくなります。

## 公開

`main` に入れただけでは公開されません。

初めに一度だけ、`apps/lp` で次の準備をします。

1. ログインして、プロジェクトを作ります。`--force` がないと、エージェントから実行したときに Pages ではなく Workers になります。

   ```sh
   npx -y wrangler@4 login
   npx -y wrangler@4 pages project create shoclip --production-branch main --force
   ```

2. Cloudflare の画面の「Web 分析」で `shoclip.pages.dev` を追加し、表示されたタグの `token` を、`src/site.ts` の `ANALYTICS_TOKEN` に入れます。プロジェクトの「Metrics」からは有効にしません。二重に数えるおそれがあります。

この番号は秘密ではありません。入れるまでは、公開のコマンドが止まります。

その後は、次のコマンドで書き出しから公開まで行います。`sitemap.xml` の日付は最後のコミットから取るので、先にコミットしておきます。

```sh
pnpm --filter lp run deploy
```
