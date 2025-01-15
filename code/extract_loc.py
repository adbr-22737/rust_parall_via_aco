import sys

def main():

    if len(sys.argv) < 2:
        print("please give at least one file for extraction")
        return
    
    for path in sys.argv[1:]:
        file = open(path)
        block_found = False
        loc_cntr = 0
        line_cntr = 0
        start_line = 0
        for line in file.readlines():
            line_cntr += 1
            if not block_found:
                if line.replace(" ","").startswith(")->Result<(usize,(Vec<usize>,usize)),String>{"):
                    start_line = line_cntr
                    block_found = True
            else:
                if line.startswith("}"):
                    # function block ends 
                    print(f"{path}\t{start_line}\t{line_cntr}\t{loc_cntr}")
                    loc_cntr = 0
                    block_found = False
                else:
                    # inside block
                    # dont count if comment
                    if line.lstrip().startswith("//"):
                        continue
                    # else trim...
                    trimmed = line
                    for c in ['(',')','{','}',';']:
                        trimmed = trimmed.replace(c,'')
                    trimmed = trimmed.strip()
                    # ...and count if not empty
                    if trimmed != "":
                        loc_cntr += 1


main()