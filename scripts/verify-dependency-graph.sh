#!/usr/bin/env bash
# 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
set -euo pipefail
python3 "$(dirname "${BASH_SOURCE[0]}")/dependency_graph.py"
