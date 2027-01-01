@echo off
setlocal
cd /d "%~dp0"
py -3 -c "import sys; sys.exit(sys.version_info < (3,9))" >nul 2>&1
if not errorlevel 1 (
  py -3 build.py
  goto end
)
python -c "import sys; sys.exit(sys.version_info < (3,9))" >nul 2>&1
if errorlevel 1 (
  echo Install Python 3.9 or newer from python.org and add it to PATH.
  goto end
)
python build.py
:end
pause
