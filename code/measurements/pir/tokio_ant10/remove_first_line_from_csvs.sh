#!/bin/bash

for i in d198 lin318
do
cd $i
for file in pir_tokio*par*csv
do
tail -n +2 $file > new_$file
done
cd ..
done

