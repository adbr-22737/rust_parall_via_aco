#!/bin/bash

#--separate-threads=yes
valgrind --tool=callgrind --cache-sim=yes --branch-sim=yes --collect-jumps=yes --collect-systime=nsec ./rust_parall_via_aco -p pir std 4 ../../TSPLIB/supported_tsp/ulysses16.tsp

#callgrind_annotate --inclusive=yes callgrind.out.*
