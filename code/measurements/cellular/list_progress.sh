#!/bin/bash

for i in $(ls -d */)
do 
echo $i
cd $i
for a in $(ls -d */)
do 
echo " > $(ls ${a}/cellular*csv | wc -l) (${a})"
done
cd ..
done
