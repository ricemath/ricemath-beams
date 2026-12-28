Plan: add csharp/pack.sh, rewrite nuget.yml without publish, csproj NativeDir <rid>/native layout, gate calls pack.sh, README 5 platforms.
Bash was denied for chmod/mkdir/echo; continuing with the file tools only. pack.sh is run as `bash csharp/pack.sh`, so no exec bit is needed.
