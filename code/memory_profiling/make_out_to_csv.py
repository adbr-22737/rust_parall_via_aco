import sys
import pandas as pd

def main():
    if len(sys.argv) < 2:
        print("Please give at least one memprof_<algo>_<lib>-<nthreads>_<instance>.out file")
        return

    dfs = []

    for path in sys.argv[1:]:
        path_split = path.split("_")
        algo = path_split[1]
        if path_split[2] == "-":
            lib = "-"
            nthreads = 0
        else:
            lib = "-".join(path_split[2].split("-")[:-1])
            nthreads = path_split[2].split("-")[-1]
        instance = path_split[3].split(".")[0]

        data = []

        file = open(path)

        for i, line in enumerate(file.readlines()):
            if i == 0:
                # skip PID
                continue

            replaced = ' '.join(line.split())
            line_split = replaced.split(": ", 1)
            data.append([line_split[0], line_split[1].split(" ")[0]]) # to remove kB from value

        file.close()

        df = pd.DataFrame(data, columns=["name", "value(kB)"])
        df['algo'] = algo
        df['lib'] = lib 
        df['nthreads'] = nthreads
        df['instance'] = instance

        dfs.append(df)

    concat = pd.concat(dfs)

    concat.to_csv("memprof_raw-summary.csv", index=False)

main()
