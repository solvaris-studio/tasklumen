## 代码签名政策 {#code-signing-policy}

这些文件尚未使用代码签名证书签名，所以 Windows 可能会对它们发出警告。除非某个版本另有说明，否则 Tasklumen 的任何文件都没有代码签名。情况一旦改变，本页会在当天更新。

我们已向 [SignPath Foundation](https://signpath.org) 申请面向开源软件的免费代码签名。

Windows 可能会显示什么，以及我们请你不要关闭什么，请看[第一次启动之前](/#first-start)。

## 检查下载的文件 {#check-a-download}

你可以检查自己拿到的是不是我们发布的文件。请将它的 SHA-256 与[首页](/#check)上的值，或版本页面上文件旁边的 `SHA256SUMS.txt` 中的值进行比较：

```
Get-FileHash .\tasklumen-setup-x64.exe
```

每个程序都由 GitHub 用公开的源代码构建，GitHub 还会记录哪个文件来自哪份源代码。你可以用 GitHub 命令行工具查询：

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

两种方法都能说明文件来自哪里，但不能证明一个程序是无害的。[源代码是公开的]({repo})。

## 程序会发送什么 {#what-the-programs-send}

未经你同意，不会发送任何内容。详情请看[隐私](/privacy/)页面。
