import pandas as pd
import matplotlib.pyplot as plt

def load_parameters(file_path):
    row_range = range(1,10)
    df = pd.read_csv(file_path, sep=',', skiprows=lambda x: x not in row_range)
    return df

def get_params_as_str(params_df):
    return",".join(params_df['name'] + '=' + params_df['value'].astype(str))

def load_info(file_path):
    row_range = range(12,16)
    df = pd.read_csv(file_path, sep=',', skiprows=lambda x: x not in row_range)
    return df

def load_callbacks(file_path):
    df = pd.read_csv(file_path, sep=',', skiprows=24)
    return df

def plot_quality_over_iterations(callback_df, title, params, save=True):
    plt.yscale("linear")
    plt.xlabel("iterations")
    plt.ylabel("solution quality")
    plt.plot(callback_df['global_best'], label='global_best')
    plt.plot(callback_df['iter_best'], label='iter_best')
    plt.legend()
    plt.title(params, fontsize=10)
    plt.suptitle(title)
    if save:
        plt.savefig(f"{title}_{params}.svg")
    else:
        plt.show()

file = "../test.csv"

params = load_parameters(file)
p_str = get_params_as_str(params)

info = load_info(file)
instance = "".join(info[info['name'] == 'instance']['value'])

callbacks = load_callbacks(file)
plot_quality_over_iterations(callbacks, instance, p_str, False)