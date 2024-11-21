#!/bin/bash

for i in eil51 kroA100 d198 lin318 #$(ls -d */)
do 
cd $i

for a in tokio #$(ls -d */)
do 
cd $a

# copy the par-1 files as seq
for f in *_par-1_*csv ; do cp $f "${f/_par-1_/_seq_}"; done

# change the nthreads,1 parameter to nthreads,0 to comply with the visualization skript
for f in *_seq_*; do sed -i -e 's/nthreads,1/nthreads,0/' $f; done

cd ..
done

cd ..
done

