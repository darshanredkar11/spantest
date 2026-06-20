def complex_function(a, b, c, d):
    if a > 0:
        if b > 0:
            if c > 0:
                if d > 0:
                    return "all_positive"
                else:
                    return "d_not_positive"
            else:
                return "c_not_positive"
        else:
            return "b_not_positive"
    else:
        return "a_not_positive"
