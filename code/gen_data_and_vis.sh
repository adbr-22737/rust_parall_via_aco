#!/bin/bash

for INSTANCE in d198 lin318
do

cd measurements/seq_mmas/${INSTANCE}

bash param_variation_${INSTANCE}.sh

cd ../../../visuals

bash vis_seq_mmas_stats.sh ${INSTANCE} 

cd ..

done