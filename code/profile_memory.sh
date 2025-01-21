#!/bin/bash

EXEC=$@

# execute
$EXEC > /dev/null &
# track pid
PID=$!

sleep 0.1

echo "PID=${PID}"
cat /proc/${PID}/status | grep kB
