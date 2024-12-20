#!/bin/bash

for lib in $(ls -d */)
do
cd $lib
for i in $(ls -d */)
do 
cd $i
for a in $(ls -d */)
do 
cd $a
for f in $(ls) 
do
if [ ! -s $f ]; then
echo "rm $f"
fi
done
cd ..
done
cd ..
done
cd ..
done
