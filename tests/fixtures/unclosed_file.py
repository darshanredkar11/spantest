def read_config(path):
    f = open(path, "r")
    data = f.read()
    return data

def safe_read(path):
    f = open(path, "r")
    try:
        data = f.read()
        return data
    finally:
        f.close()
