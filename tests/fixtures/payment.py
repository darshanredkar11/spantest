def transfer(balance, amount, verified):
    if not verified:
        return "DENIED"

    if amount <= 0:
        return "INVALID"

    if amount > balance:
        return "INSUFFICIENT"

    return "SUCCESS"
