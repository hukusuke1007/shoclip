# 配布の手順

GitHub Releases に、macOS は署名と公証を受けたアプリを、Linux は `.deb` を置く。人は `.dmg`、`.deb`、`curl` の1行のどれかで入れ、入れた後はアプリの中から更新する。

まだ何も配っていない。`pnpm dist` で署名と公証が通ることは、2026-12-30 に手元の Mac で確かめた。`.deb` を作って入れ、アプリの中から更新することは、2026-12-31 に仮想マシンの Ubuntu 26.04（arm64）で、試験用の鍵を使って確かめた。GitHub Actions でのビルドとリリースは、一度も動かしていない。最初の公開は「[最初の公開](#最初の公開)」の順に進める。

## 配るもの

`pnpm dist`（[`scripts/dist.sh`](../scripts/dist.sh)）が、ビルド、署名、公証をして、`target/dist/upload/` に揃える。使用中のアプリ（`target/quick`）は書き換えない。

| ファイル | 使うところ |
| --- | --- |
| `ShoClip.dmg` | ダウンロードして入れる人 |
| `ShoClip.app.tar.gz` | `install.sh` と、アプリの更新 |
| `latest.json` | アプリが新しい版を調べるときに読む。版、更新に使うファイルの URL、その署名 |
| `SHA256SUMS` | `install.sh` が、壊れていないかを確かめる |

Linux の分は、Ubuntu で `scripts/dist-linux.sh` を実行すると、同じフォルダにできる。CPU ごとに作る。

| ファイル | 使うところ |
| --- | --- |
| `ShoClip-linux-x64.deb`、`ShoClip-linux-arm64.deb` | ダウンロードして入れる人、`install.sh`、アプリの更新 |
| 同じ名前の `.sig` | 更新に付ける署名。`scripts/gather.sh` が `latest.json` に写すので、配らない |

名前に版を入れないので、最新の版はいつも `https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg` で受け取れる。版は `Cargo.toml` の `[workspace.package]` の `version` で決まる。対象は、Apple silicon の Mac と macOS 14 以降、x64 か arm64 の Ubuntu 26.04 以降。

## `install.sh`

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

macOS では、次のように入れる。

- すべて受け取り、`SHA256SUMS`、署名したチーム、Apple の公証を確かめてから、入れ替える。失敗したら前の版を残す。
- チームまで見るのは、ほかの開発者が同じバンドル ID で公証を受けたアプリを、断るため。証明書のチームを変えたら、`install.sh` の `subject.OU` も直す。違っていれば `pnpm dist` が止まる。
- `/Applications` に置く。書けなければ `~/Applications` に置く。パスワードを求めず、シェルの設定ファイルを書き換えない。
- `~/.local/bin/shoclip` を、置いたアプリの実行ファイルへのリンクにする。別の `shoclip` があれば、上書きせずに伝える。
- 動いている ShoClip は終わらせない。録画中だと、その録画が失われる。開き直すように案内する。

Linux では、Ubuntu 26.04 以降かと `SHA256SUMS` を確かめ、`.deb` を apt で入れる。要るライブラリも一緒に入り、後から apt で消せる。`sudo` がパスワードを尋ねる。`/usr/bin/shoclip` がコマンドになるので、リンクは作らない。

`scripts/test-install.sh` が、偽の配布元と一時フォルダで確かめる。`pnpm check` に入っている。

## 新しい版を出す

1. `main` で `pnpm release 0.2.0` を実行する。検査を通してから、版を書き換え、コミットとタグを GitHub に送る。
2. [`release.yml`](../.github/workflows/release.yml) が、macOS と Linux（x64、arm64）の分を作り、`scripts/gather.sh` でまとめて、[Releases](https://github.com/hukusuke1007/shoclip/releases) に下書きを作る。変更点の文を整え、`.dmg` と `.deb` を入れて動くことを確かめる。
3. 「Publish release」を押す。使っている人のアプリに、起動したときか1時間以内に知らせが出る。

下書きのうちは、誰にも届かない。`0.2.0-beta.1` のように `-` を含む版はプレリリースになり、アプリの更新と `install.sh` には出てこない。途中で失敗したら、番号を1つ進めて出し直す。

タグを付けずに試すには、Actions の画面で「Release」の「Run workflow」を押す。ファイルを作るところまで動き、リリースは作らない。

## 証明書と鍵

チャット、リポジトリ、ログに書かない。氏名とチーム ID も書かない。チーム ID だけは、`install.sh` が署名を確かめるのに要るので、そこにだけ書く（2026-12-30 に決めた）。配ったアプリの署名からも読める。同じ名前の環境変数を渡すと、そちらを使う。

| 環境変数 | 値 | 渡さないとき |
| --- | --- | --- |
| `APPLE_SIGNING_IDENTITY` | Developer ID Application 証明書の名前 | キーチェーンにあるもの |
| `APPLE_API_KEY_PATH`、`APPLE_API_KEY`、`APPLE_API_ISSUER` | 公証に使う API キー | `~/.appstoreconnect/` |
| `TAURI_SIGNING_PRIVATE_KEY` | 更新に付ける署名の秘密鍵 | `~/.tauri/shoclip-updater.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | そのパスワード | キーチェーンの `shoclip-updater-key` |

Linux の `.deb` に使うのは、表の下の2つだけ。`scripts/dist-linux.sh` には、必ず環境変数で渡す。

**更新の秘密鍵をなくすと、配った版から更新できなくなる。** 別の場所に控えを置く。公開鍵は `tauri.conf.json` にある。

Developer ID Application 証明書の期限は 2028-01-26。それまでに作り直し、GitHub にも登録し直す。期限が切れても、配った版はそのまま動くが、新しい版に署名できなくなる。

### 鍵を GitHub に登録する

最初の1回と、証明書を作り直したときに行う。鍵を置く Environment は、無料プランでは公開リポジトリでしか使えない。

1. 「キーチェーンアクセス」の「自分の証明書」で、「Developer ID Application」の行だけを選び、`.p12` で書き出す。
2. `scripts/release-secrets.sh <書き出した証明書.p12>` を実行し、書き出すときに決めたパスワードを入れる。値は画面に出ない。
3. 書き出した `.p12` を消す。

値は Environment「release」の Secrets に入り、`main` か `v*` のタグで動いたワークフローだけが読める。

## 最初の公開

1. `pnpm dist` で、署名と公証が通ることを確かめる。2026-12-30 に済ませた。
2. リポジトリを公開する。非公開の間は、`install.sh` もリリースも受け取れない。
3. 鍵を GitHub に登録し、`pnpm release 0.1.0` で下書きを作り、確かめて公開する。
4. 公開した URL から `curl` の1行で入れ、`shoclip --version` と `shoclip shot` が動くことを確かめる。
5. README の「Running it」と「動かす」に、`.dmg` と `.deb` のリンクと `curl` の1行を載せる。先に載せると、動かない手順になる。公式サイトの「Linux 版は準備中」も直す（[直す所](LINUX.md#公式サイト)）。
6. 公式サイトを公開する（[手順](../apps/lp/README.md#公開)）。ダウンロードと GitHub のリンクは、リポジトリとリリースを公開するまで開けないので、最後にする。
