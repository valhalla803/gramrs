import os
import time
import tgcrypto
import gramrs

key = os.urandom(32)
iv = os.urandom(32)

# Verify bit-for-bit identical output first
sample = os.urandom(1024)
assert gramrs.ige256_encrypt(sample, key, iv) == tgcrypto.ige256_encrypt(sample, key, iv)
assert gramrs.ige256_decrypt(sample, key, iv) == tgcrypto.ige256_decrypt(sample, key, iv)
print("Output check: 100% identical to TgCrypto!\n")

for size_kb, iters in [(1, 50_000), (64, 2_000), (1024, 200), (10240, 20)]:
    data = os.urandom(size_kb * 1024)
    total_mb = (len(data) * iters) / (1024 * 1024)

    t0 = time.perf_counter()
    for _ in range(iters):
        tgcrypto.ige256_encrypt(data, key, iv)
    tg_time = time.perf_counter() - t0

    t0 = time.perf_counter()
    for _ in range(iters):
        gramrs.ige256_encrypt(data, key, iv)
    gr_time = time.perf_counter() - t0

    tg_mbps = total_mb / tg_time
    gr_mbps = total_mb / gr_time
    speedup = tg_time / gr_time

    print(
        f"Size {size_kb:5d} KB | "
        f"TgCrypto: {tg_mbps:7.1f} MB/s ({tg_time:.3f}s) | "
        f"GramRs: {gr_mbps:7.1f} MB/s ({gr_time:.3f}s) | "
        f"Ratio: {speedup:.2f}x"
    )
