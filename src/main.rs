fn main() {
    let names = vec!["Анна", "Борис", "Виктория"];
    
    for name in &names { // Заимствуем вектор
        println!("Имя: {}", name);
    }
    
    // Если нужно изменить значения:
    let mut scores = vec![0, 10, 20];
    for score in &mut scores {
        *score += 5; // Разыменовываем и изменяем значение
    }
}
