#!/bin/bash

for i in pir island cellular cgms
do 
cd $i
for k in eil51 kroA100 d198 lin318
do 
cd $k
python3 ../../../visuals/visualize_callbacks.py plot-convergence-across-libs $(find . -name "bench*csv")
mkdir -p ../../summary/${k}
for f in $(ls convergence-*)
do 
mv $f ../../summary/${k}/
done
cd ..
done
cd ..
done 

eog $(find summary -name "*svg")
