#!/bin/bash

file=$1

tmp=$(cat $file | grep "(peak)" | awk -F '(peak)' '{print $1}' | awk '{n=split($0, a, ", ")}; {print a[n]}')

peak_snap=${tmp% (}

if [[ "$peak_snap" == *[* ]]; then
peak_snap=$(echo $peak_snap | awk '{n=split($0, a, "[")}; {print a[n]}')
fi

#echo $peak_snap

#echo "  n        time(i)         total(B)   useful-heap(B) extra-heap(B)    stacks(B)"

record=$(cat $file | grep " ${peak_snap} " | grep -v "|" | tail -n 1)

info=$(echo $file | awk '{n=split($0, a, "/")}; {print a[n]}' | awk '{split($0, a, ".")}; {print a[1]}' | awk '{split($0, a, "_")}; {print a[2] " " a[3] " " a[4] " " a[5]}')

echo "${info} ${record}" | sed 's/[ ][ ]*/ /g' | sed 's/,//g'
