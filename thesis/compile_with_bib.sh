#!/bin/bash

pdflatex -shell-escape thesis.tex
bibtex thesis.aux
pdflatex thesis.tex
pdflatex thesis.tex

