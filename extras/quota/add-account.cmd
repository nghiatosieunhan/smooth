@echo off
rem Sign in one more Antigravity account to track in Smooth.
echo Sign in with the account you want to track, then type /exit.
wsl -d Ubuntu --exec bash -lc "d=~/agy-accounts/$(date +%%y%%m%%d-%%H%%M%%S) && mkdir -p $d && cd /tmp && HOME=$d exec $HOME/.local/bin/agy"
schtasks /Run /TN SmoothAntigravityQuota >nul
echo Done. The account shows up in Smooth within a minute or two.
pause
