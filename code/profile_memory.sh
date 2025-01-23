#!/bin/bash

EXEC=$@

# execute
$EXEC > /dev/null &
# track pid
PID=$!

sleep 0.5

echo "PID=${PID}"
cat /proc/${PID}/status | grep kB

sleep 0.1

kill $PID
