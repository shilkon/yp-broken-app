# yp-broken-app

В ветке `reference` находится reference-app - исправленная и оптимизированная версия.

В artifacts/unoptimized/flamegraph.svg отчётливо видно, что большую часть времени занимают сортировки при каждом добавлении (slow_dedup) и рекурсивные вызовы (slow_fib)

Я работал в WSL, и поэтому, вероятно, столкнулся с проблемами:
- Valgrind не смог увидеть проблему в leak_buffer (тест counts_non_zero_bytes), в то время как sanitizer (address) нашёл memory leak.