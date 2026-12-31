# windOS · Simo Island

A small Windows desktop companion. The first feature is an always-on-top media island for players that share their playback session with Windows. It leaves Explorer, the taskbar and startup settings untouched.

## تشغيل النسخة الأولى

على Windows 11 x64، حمّل المشروع من **Code → Download ZIP** وفك الضغط. إلا عندك [‎.NET 10 SDK](https://dotnet.microsoft.com/download/dotnet/10.0) شغّل **Run.cmd**. تقدر حتى تفتح المجلد فـ VS Code وتكتب `dotnet run` فالتيرمينال.

شغّل أغنية في مشغل كيعرض معلوماتها لويندوز. كليك على الجزيرة باش تفتح التحكم، أو جرّها من العنوان. كليك يمين كيعطيك التوسيط والخروج. إلا ما كانش مشغل متوافق غادي تبان الساعة.

## Build on Windows

```powershell
dotnet build -c Release
dotnet publish -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o out
```

Run `out\SimoIsland.exe`. The SDK is only needed to build. No administrator access is needed to run the app.

## Smoke test

- Start without a player. Check the clock, expand and collapse, drag and recenter.
- Start a supported player. Verify title, artist, artwork and playback. Some players do not expose skip commands or artwork.
- Change tracks, switch the active player and close it. Check for stale artwork and verify the clock returns when no session remains.
- Right-click → Exit. Confirm the process closes. Measure idle CPU and memory in Task Manager after a minute.

The island reacts to Windows media events. The clock updates once a minute. No browser, network service or continuous rendering loop. Performance on physical hardware is unmeasured. The dock, Quick Panel and widgets are future work.
