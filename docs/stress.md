# stress simulation

All durations in milliseconds. Raw CSV values are host T-states.

| Operation | n | Median submit | Median ack | Max ack | Max poll gap through submit |
|---|---:|---:|---:|---:|---:|
| baseline | 8 | 0.021 | 0.323 | 0.421 | 0.021 |
| single | 8 | 0.155 | 0.669 | 12.788 | 0.098 |
| position | 8 | 0.559 | 5.438 | 8.526 | 0.416 |
| switches | 8 | 0.559 | 8.063 | 8.157 | 0.416 |
| inverse | 8 | 0.829 | 8.299 | 8.382 | 0.135 |
| solid | 8 | 0.290 | 7.733 | 7.760 | 0.380 |
| span24 | 8 | 3.407 | 10.849 | 10.988 | 0.416 |
| sequential | 8 | 12.905 | 25.748 | 38.553 | 0.575 |
| rom64 | 8 | 53.208 | 56.048 | 59.131 | 3.449 |
| clear | 3 | 0.290 | 27.569 | 29.088 | 0.135 |
| full | 1 | 1007.644 | 1021.999 | 1021.999 | 3.066 |
| extended | 1 | 43.487 | 70.145 | 70.145 | 0.575 |
| panel | 1 | 410.807 | 437.394 | 437.394 | 2.938 |
| animate | 84 | 15.130 | 23.591 | 29.683 | 3.163 |

22.57 updates/s over 83 ack intervals. Median 45.57 ms, maximum 50.66 ms.

Matrix injection to RAM, including the two long-gap replays, took 0.124 ms median and 3.499 ms maximum.
