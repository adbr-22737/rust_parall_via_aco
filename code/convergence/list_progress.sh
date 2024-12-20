#!/bin/bash

for lib in $(ls -d */)
do
echo $lib
cd $lib
for i in $(ls -d */)
do 
echo "  $i"
cd $i
for a in $(ls -d */)
do 
echo "    bench   $(ls ${a}/bench*csv | wc -l) (${a})"
done
cd ..
done
cd ..
done
