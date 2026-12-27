## コード署名ポリシー {#code-signing-policy}

ファイルには、まだコード署名証明書による署名がありません。そのため、Windows が警告することがあります。リリースに別の記載がない限り、Tasklumen のどのファイルにもコード署名はありません。状況が変わったら、その日のうちにこのページを更新します。

オープンソース向けの無料のコード署名を [SignPath Foundation](https://signpath.org) に申請しました。

Windows に表示される可能性のあるものと、オフにしないでいただきたいものは、[初めて起動する前に](/#first-start)にあります。

## ダウンロードしたファイルを確認する {#check-a-download}

公開したものと同じファイルかどうかを確認できます。ファイルの SHA-256 を、[ホーム ページ](/#check)の値か、リリース ページでファイルと一緒に公開している `SHA256SUMS.txt` の値と比べてください:

```
Get-FileHash .\tasklumen-setup-x64.exe
```

どのプログラムも、公開されているソースから GitHub がビルドし、どのファイルがどのソースから作られたかの記録を残しています。この記録は GitHub のコマンド ラインで確認できます:

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

どちらの方法でも、わかるのはファイルの出どころです。プログラムが無害であることの証明にはなりません。[ソース コードは公開されています]({repo})。

## プログラムが送信するもの {#what-the-programs-send}

同意なしには何も送信しません。詳しくは[プライバシー](/privacy/)のページをご覧ください。
