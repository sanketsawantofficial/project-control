# limit=290
choco install ffmpeg -y --no-progress | Select -Last 2; $env:Path += ";C:\ProgramData\chocolatey\bin"
(Get-Command ffmpeg).Source
Start-Process -WindowStyle Hidden cmd '/c for /l %i in (1,1,50) do ffmpeg -hide_banner -loglevel error -listen 1 -i rtmp://127.0.0.1:1935/live/x -c copy -f null - >> C:\rtmp.txt 2>&1'
Obs SetStreamServiceSettings '{"streamServiceType":"rtmp_custom","streamServiceSettings":{"server":"rtmp://127.0.0.1:1935/live","key":"x","use_auth":false}}'
Obs GetStreamServiceSettings
