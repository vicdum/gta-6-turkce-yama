@echo off
chcp 65001 >nul
cd /d "%~dp0"
where pythonw >nul 2>&1
if %errorlevel%==0 (
    start "" pythonw "%~dp0gta6_console_tr.py"
) else (
    python "%~dp0gta6_console_tr.py"
)
