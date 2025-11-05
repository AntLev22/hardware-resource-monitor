![Build Status](https://github.com/AntLev22/hardware-resource-monitor/actions/workflows/ci.yml/badge.svg)
\# Hardware Resource Monitor



Простий кросплатформений монітор використання CPU та RAM у терміналі.  

Розроблений на Rust. Працює на Windows, Linux та macOS.



---



\## Функціональність

\- Відображення завантаження CPU у %

\- Відображення використання оперативної памʼяті у % та MB

\- Оновлення даних у реальному часі

\- Логування метрик у `metrics.csv` для контрольних прикладів

\- Стабільне завершення роботи, відновлення терміналу при помилках



---



\## Управління

| Клавіша | Функція |

|--------|--------|

| `q`    | Вихід з програми |

| `r`    | Скидання історії метрик |



---



\## Встановлення та запуск

\### Встановити Rust

https://rustup.rs



\### Клонувати репозиторій і запустити

```bash

git clone https://github.com/AntLev22/hardware-resource-monitor.git

cd hardware-resource-monitor

cargo run --release

