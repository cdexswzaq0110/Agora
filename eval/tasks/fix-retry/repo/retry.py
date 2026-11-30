import time


def retry(fn, attempts=3, base_delay=0.5, exceptions=(Exception,), sleep=time.sleep):
    """Call fn(); on failure wait and try again, up to `attempts` calls in total."""
    for i in range(attempts - 1):
        try:
            return fn()
        except exceptions:
            sleep(base_delay * i)
    return None
