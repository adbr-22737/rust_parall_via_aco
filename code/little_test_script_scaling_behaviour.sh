#!/bin/bash

for t in 1 2 3 4 6 7 9 12 13 16 18 20 24
do
for k in 0 1 2 3 4
do
echo "${t},${k}" >> test_tokio.csv
./rust_parall_via_aco -p pir tokio $t ../../TSPLIB/supported_tsp/eil51.tsp | grep seq_mmas >> test_tokio.csv
done 
done

