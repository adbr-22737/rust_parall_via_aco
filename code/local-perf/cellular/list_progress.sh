#!/bin/bash

for i in eil51 kroA100 d198 lin318
do 
echo $i
cd $i
for a in $(ls -d */)
do 
echo " > perf   $(ls ${a}/perf*out | wc -l) (${a})"
echo " > bench  $(ls ${a}/bench*csv | wc -l) (${a})"
done
cd ..
done
