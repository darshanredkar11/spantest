function processMatrix(matrix) {
    const result = [];
    for (let i = 0; i < matrix.length; i++) {
        const row = [];
        for (let j = 0; j < matrix[i].length; j++) {
            for (let k = 0; k < matrix[i][j].length; k++) {
                row.push(matrix[i][j][k] * 2);
            }
        }
        result.push(row);
    }
    return result;
}

function factorial(n) {
    if (n <= 1) return 1;
    return n * factorial(n - 1);
}
