"""Scratch only: runs argv[1:] as ci_layer.py does (a Python PID 1 that waits for its own child only and reaps no
orphan), so the container behaves as CI's python layer."""
import subprocess
import sys

sys.exit(subprocess.run(sys.argv[1:], check=False).returncode)
