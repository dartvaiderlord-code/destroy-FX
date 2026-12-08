# Destroy FX Native — 0.1.0 alpha
Нативный экспериментальный порт. Windows x64 и Android ARM64, Rust / egui / OpenGL; без HTML, JavaScript и WebView. Java-класс на Android нужен только для системного выбора/сохранения файлов (Storage Access Framework), не для интерфейса.

## Первая альфа
Общая сцена, слои Destroy FX / Разрушитель / Хрома, перестановка, копирование и отключение, индивидуальные спрайты, скрытие геометрии, разметка зон и множественный выбор, физика цельных зон и фрагментов, частицы, перекраска, пикселизация, таймлайн, PNG / атлас / GIF, проекты JSON, библиотека пресетов с импортом/экспортом JSON. Экспорт анимации в фоновом потоке с отменой.
Движок написан заново: алгоритмы, пресеты и визуальный результат первой альфы приближённые; полная совместимость со старым HTML-проектом, нерегулярные края, точные цветовые гармонии и сложные эффекты ещё требуют переноса. Собственные пресеты пока хранятся в сессии, для сохранения используйте экспорт JSON. Поддержка сенсорного управления требует проверки на устройстве.

## Windows
В папке native: cargo run --release --bin DestroyFX
## Android
JDK 17, SDK 35, NDK 27, Gradle 8.9, cargo-ndk. 
rustup target add aarch64-linux-android
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release --lib
gradle -p android :app:assembleDebug
APK: android/app/build/outputs/apk/debug/app-debug.apk
## Тесты
cargo test --lib
