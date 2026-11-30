import time


def retry(fn, attempts=3, base_delay=0.5, exceptions=(Exception,), sleep=time.sleep):
    """Call fn(); on failure wait base_delay * 2**i and try again, up to `attempts` calls in total."""
    if attempts < 1:
        raise ValueError("attempts must be >= 1")
    for i in range(attempts):
        try:
            return fn()
        except exceptions:
            if i == attempts - 1:
                raise
            sleep(base_delay * 2 ** i)
