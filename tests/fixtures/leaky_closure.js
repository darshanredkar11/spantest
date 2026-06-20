function createHandler() {
    let cache = {};

    return function handler(data) {
        if (data in cache) {
            return cache[data];
        }
        let result = process(data);
        cache[data] = result;
        return result;
    };
}

function process(x) {
    return x * 2;
}
