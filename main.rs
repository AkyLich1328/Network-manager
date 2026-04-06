//ПРОГРАММА БУДЕТ РАБОТАТЬ ТОЛЬКО НА РУССКОЙ ВИНДЕ
//ДЛЯ ТОГО ЧТО БЫ РАБОТАЛО И НА АНГЛИЙСКОЙ НУЖНО КОВЫРЯТЬ ФУНКЦИЮ ПАРСЕРА
//самое забавное то что сейчас 3:40 и я занимаюсь этой хуйней для тебя Женя
//мне на работу вставать через час а я все еще не сплю и документирую всю эту хуйню
//хотя ладно пизжю документирую я все для себя, ты врятли код будешь анализировать потому что нахуй оно тебе надо
//В ПЛАНАХ
//использовать raw сокеты вместо вызова ping
//сделать структуры что бы было красивей

use std::process::Command;
use std::fs::OpenOptions;
use std::io::{self, Write, stdout};
use std::thread;
use std::time::Duration;
use chrono::Local;
use encoding_rs::IBM866; //для русской винды

// Функция для парсинга средней задержки из вывода ping (чат гпт рулит)
fn parse_latency_single(output: &str) -> Option<u32> {
    //перебор строки по символам
    for line in output.lines() {
        //если символы равны
        if line.contains("время=") {
            //Some нужно для того что бы узнать есть ли в переменной значение
            if let Some(pos) = line.find("время=") {
                let start = pos + "время=".len();
                let end = line[start..].find("мс")? + start;
                let number_str = &line[start..end].trim();
                if let Ok(ms) = number_str.parse::<u32>() {
                    return Some(ms);
                }
            }
        }
    }
    None
}

// Функция для записи в лог файл
fn log_event(file: &mut std::fs::File, message: &str) {
    //получения даты и время
    let now = Local::now();
    let time_str = now.format("[%Y-%m-%d] -> %H:%M").to_string();

    //форматирование строки
    let line = format!("{} {}\n", time_str, message);

    //запись в файл
    file.write_all(line.as_bytes()).expect("Не удалось записать в файл");
    file.flush().unwrap();
}

/// Возвращает среднюю задержку в мс
fn avg_latency(total_latency: u64, success_count: u64) -> u64 {
    if success_count > 0 { total_latency / success_count } 
    else { 0 }
}

fn main() {
     //сделал переменные u64 а не u32 для того что бы программа хорошо работала в долгострое и не забивались переменные
    let mut delay_write_file:   String  = String::new();        //количество отправок для логированния
    let mut total_latency:      u64     = 0;                    //сумма задержек
    let mut success_count:      u64     = 0;                    //количество успешных отправок
    let mut fail_count:         u64     = 0;                    //количество неудачных отправок
    let mut delay_send:         String  = String::new();        //задержка отправки

    println!("Введите количество после которого будут записываться в файл: ");
    io::stdin()
        .read_line(&mut delay_write_file)
        .expect("Не удалось прочитать строку");

    //пересоздаем переменную как число (называется затемнение переменной, прочитал в книжке RustBook)
    //т.е освобождаем из памяти 24 байта которых занимает чистая структура String без строк + байты которые добавляются со строкоми
    //и создаем новую u32 (uint32_t в с++) 4 байт
    
   let delay_write_file: u64 = match delay_write_file.trim().parse() {
        Ok(num) => {
            // если ввёл 0, возвращаем 1 для того что бы не было ошибок деления на 0, т.к мы используем
            // остаток от деления в проверках для логирования ниже
            // если число < 0 то автоматически кидает Err, это из за типа данных u64 так как он unsigned, т.е не может быть отрицательным
            if num == 0 {
                //panic!("Введите число больше 0"); 
                1 
            } 
            //возвращаем стандартную строку
            else { num }
        },
        Err(_) => { panic!("Введите число которое > 0"); }
    };

    println!("Введите задержку пропинговки");

    //действуем по аналогии сверху, ввод пользователя, затемнение и проверка
    //только пересоздаем delay_send как u64 а не u8, потому что Duration::from_secs хавает только u64 число в аргументе
    //можно было бы сделать через delay_send as u64 но в этом смысла нет, так как в итоге все равно будет u64 
    //лишняя морока, а так и без преобразования четко

    io::stdin()
        .read_line(&mut delay_send)
        .expect("Не удалось прочитать строку");

    let delay_send: u64 = match delay_send.trim().parse() {
        Ok(num) => { if num == 0 { 1 } else { num } }
        Err(_) => { panic!("Введите число которое > 0")}
    };

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("ping_log.txt")
        .expect("Не удалось открыть файл");

    //для винды/линукса
    let count_flag = if cfg!(target_os = "windows") { "-n" } else { "-c" };
    let ping_target = "google.com";

    loop {
        // Выполняем ping
        let output = Command::new("ping")
            .args([count_flag, "1", ping_target])
            .output()
            .expect("Не удалось выполнить ping");

        // декодируем строку (для русской версии винды)
        let (text, _, _) = IBM866.decode(&output.stdout);

        //Когда пакет успешно отправлен и получил ответ
        if output.status.success() {
            success_count += 1;

            if let Some(latency) = parse_latency_single(&text) {
                //так как latency == u32 а total_latency == u64
                //преобразуем latency в u64 потому что u64 и u32 не работают правильно друг с другом
                total_latency += latency as u64; 
            }

            // Каждые N успешных пингов логируем
            if success_count % delay_write_file == 0 {
                let log_msg = format!("{} успешных подключений [{}] неуспешных -> средняя задержка: {} мс", success_count,fail_count, avg_latency(total_latency,success_count));
                log_event(&mut file, &log_msg);
            }
        } 
        else {
            fail_count += 1;

            // Каждые N неуспешных пингов логируем 
            if fail_count % delay_write_file == 0 {
                log_event(&mut file, &format!("### {} неуспешных подключений", fail_count));
            }
        }

        // Консольный вывод
        print!("\rSuccess: {}, Fail: {}, Средняя задержка: {} мс", success_count, fail_count, avg_latency(total_latency,success_count));

        stdout().flush().unwrap(); //очистка консоли

        thread::sleep(Duration::from_secs(delay_send));
    }
}