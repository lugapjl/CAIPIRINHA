// Five messages per period, ordered consistently across languages.
type Period = 'night' | 'morning' | 'afternoon' | 'evening'
type GreetingSet = Record<Period, { title: string; messages: readonly string[] }>

const greetings: Record<string, GreetingSet> = {
  'pt-BR': {
    night: { title: 'Boa madrugada', messages: ['O sono ficou em Vice City?', 'As ruas estão vazias. Bora dar uma volta?', 'Só mais um rolê antes de dormir?', 'Essa hora até o trânsito de Leonida sossega.', 'Ainda acordado? A rádio de Vice City também.'] },
    morning: { title: 'Bom dia', messages: ['Café na mão e rádio ligada?', 'O sol já nasceu em Vice City.', 'Um passeio pela praia antes dos compromissos?', 'Hoje o trânsito de Leonida começa cedo.', 'Acordou com vontade de dirigir sem destino?'] },
    afternoon: { title: 'Boa tarde', messages: ['Uma voltinha por Vice City no intervalo?', 'Sol forte, rádio ligada. Falta só escolher o carro.', 'Os compromissos esperam. Vice City também.', 'Vai de praia ou de trânsito hoje?', 'A tarde está boa para conhecer Leonida.'] },
    evening: { title: 'Boa noite', messages: ['Acordado até tarde?', 'Último rolê antes de dormir?', 'A cidade acendeu as luzes. Bora sair?', 'Que tal dirigir por Vice City à noite?', 'Rádio ligada e estrada pela frente?'] },
  },
  en: {
    night: { title: 'Good evening', messages: ['Did you leave your sleep in Vice City?', 'The streets are quiet. Up for a drive?', 'One last drive before bed?', 'Even Leonida traffic slows down at this hour.', 'Still up? So is Vice City radio.'] },
    morning: { title: 'Good morning', messages: ['Coffee in hand and the radio on?', 'The sun is up in Vice City.', 'A beach drive before the day gets busy?', 'Leonida traffic starts early today.', 'Feel like driving with nowhere to be?'] },
    afternoon: { title: 'Good afternoon', messages: ['A quick drive around Vice City on your break?', 'Sunshine and the radio on. Just pick a car.', 'Your to-do list can wait. Vice City can too.', 'Beach or traffic today?', 'Nice afternoon to see more of Leonida.'] },
    evening: { title: 'Good evening', messages: ['Staying up late?', 'One last drive before bed?', 'The city lights are on. Heading out?', 'How about a night drive through Vice City?', 'Radio on, open road ahead?'] },
  },
  es: {
    night: { title: 'Buenas noches', messages: ['¿Dejaste el sueño en Vice City?', 'Las calles están tranquilas. ¿Damos una vuelta?', '¿Un último paseo antes de dormir?', 'A estas horas hasta el tráfico de Leonida descansa.', '¿Sigues despierto? La radio de Vice City también.'] },
    morning: { title: 'Buenos días', messages: ['¿Café en mano y radio encendida?', 'Ya salió el sol en Vice City.', '¿Un paseo por la playa antes de las obligaciones?', 'Hoy el tráfico de Leonida empieza temprano.', '¿Te apetece conducir sin rumbo?'] },
    afternoon: { title: 'Buenas tardes', messages: ['¿Una vuelta por Vice City en el descanso?', 'Sol y radio encendida. Solo falta elegir coche.', 'Las obligaciones esperan. Vice City también.', '¿Playa o tráfico hoy?', 'Buena tarde para conocer Leonida.'] },
    evening: { title: 'Buenas noches', messages: ['¿Te quedas despierto hasta tarde?', '¿Un último paseo antes de dormir?', 'La ciudad encendió las luces. ¿Salimos?', '¿Qué tal conducir por Vice City de noche?', '¿Radio encendida y carretera por delante?'] },
  },
  fr: {
    night: { title: 'Bonsoir', messages: ['Le sommeil est resté à Vice City ?', 'Les rues sont calmes. On fait un tour ?', 'Un dernier tour avant de dormir ?', 'À cette heure, même la circulation de Leonida se calme.', 'Encore debout ? La radio de Vice City aussi.'] },
    morning: { title: 'Bonjour', messages: ['Café en main et radio allumée ?', 'Le soleil est levé à Vice City.', 'Un tour à la plage avant les obligations ?', 'La circulation commence tôt à Leonida.', 'Envie de rouler sans destination ?'] },
    afternoon: { title: 'Bon après-midi', messages: ['Un tour de Vice City pendant la pause ?', 'Du soleil et la radio. Reste à choisir la voiture.', 'Les obligations attendront. Vice City aussi.', 'Plage ou circulation aujourd’hui ?', 'Bel après-midi pour découvrir Leonida.'] },
    evening: { title: 'Bonsoir', messages: ['Vous veillez tard ?', 'Un dernier tour avant de dormir ?', 'La ville s’illumine. On sort ?', 'Une balade nocturne dans Vice City ?', 'La radio allumée et la route devant vous ?'] },
  },
  de: {
    night: { title: 'Gute Nacht', messages: ['Den Schlaf in Vice City gelassen?', 'Die Straßen sind leer. Lust auf eine Runde?', 'Noch eine Fahrt vor dem Schlafengehen?', 'Um diese Zeit wird selbst Leonidas Verkehr ruhiger.', 'Noch wach? Vice Citys Radio auch.'] },
    morning: { title: 'Guten Morgen', messages: ['Kaffee in der Hand und Radio an?', 'In Vice City ist die Sonne schon aufgegangen.', 'Vor den Pflichten noch eine Fahrt zum Strand?', 'Leonidas Verkehr beginnt heute früh.', 'Lust, einfach ohne Ziel loszufahren?'] },
    afternoon: { title: 'Guten Tag', messages: ['In der Pause eine Runde durch Vice City?', 'Sonne und Radio. Fehlt nur noch das Auto.', 'Die Pflichten warten. Vice City auch.', 'Heute Strand oder Stadtverkehr?', 'Ein guter Nachmittag, um Leonida zu erkunden.'] },
    evening: { title: 'Guten Abend', messages: ['Heute länger wach?', 'Noch eine Runde vor dem Schlafengehen?', 'Die Lichter der Stadt sind an. Gehen wir raus?', 'Lust auf eine Nachtfahrt durch Vice City?', 'Radio an und die Straße vor dir?'] },
  },
  it: {
    night: { title: 'Buonanotte', messages: ['Hai lasciato il sonno a Vice City?', 'Le strade sono tranquille. Facciamo un giro?', 'Un ultimo giro prima di dormire?', 'A quest’ora anche il traffico di Leonida si calma.', 'Ancora sveglio? Anche la radio di Vice City.'] },
    morning: { title: 'Buongiorno', messages: ['Caffè in mano e radio accesa?', 'Il sole è già sorto a Vice City.', 'Un giro in spiaggia prima degli impegni?', 'Oggi il traffico di Leonida comincia presto.', 'Ti va di guidare senza meta?'] },
    afternoon: { title: 'Buon pomeriggio', messages: ['Un giro a Vice City durante la pausa?', 'Sole e radio accesa. Manca solo l’auto.', 'Gli impegni aspettano. Anche Vice City.', 'Oggi spiaggia o traffico?', 'Un bel pomeriggio per scoprire Leonida.'] },
    evening: { title: 'Buonasera', messages: ['Fai tardi stasera?', 'Un ultimo giro prima di dormire?', 'La città ha acceso le luci. Si esce?', 'Un giro notturno per Vice City?', 'Radio accesa e strada davanti?'] },
  },
  pl: {
    night: { title: 'Dobry wieczór', messages: ['Sen został w Vice City?', 'Ulice opustoszały. Jedziemy się przejechać?', 'Jeszcze jedna przejażdżka przed snem?', 'O tej porze nawet ruch w Leonidzie cichnie.', 'Jeszcze nie śpisz? Radio w Vice City też nie.'] },
    morning: { title: 'Dzień dobry', messages: ['Kawa w dłoni i radio włączone?', 'W Vice City słońce już wstało.', 'Przejażdżka na plażę przed obowiązkami?', 'Ruch w Leonidzie zaczyna się wcześnie.', 'Masz ochotę pojeździć bez celu?'] },
    afternoon: { title: 'Dzień dobry', messages: ['Mała przejażdżka po Vice City w przerwie?', 'Słońce i radio. Zostało wybrać samochód.', 'Obowiązki poczekają. Vice City też.', 'Dziś plaża czy miejski ruch?', 'Dobre popołudnie, żeby poznać Leonidę.'] },
    evening: { title: 'Dobry wieczór', messages: ['Dziś do późna?', 'Ostatnia przejażdżka przed snem?', 'Miasto rozświetlone. Wychodzimy?', 'Nocna jazda po Vice City?', 'Radio gra, a droga przed tobą?'] },
  },
  tr: {
    night: { title: 'İyi geceler', messages: ['Uykuyu Vice City’de mi bıraktın?', 'Sokaklar sakin. Bir tur atalım mı?', 'Uyumadan önce son bir tur?', 'Bu saatte Leonida trafiği bile sakinleşir.', 'Hâlâ ayakta mısın? Vice City radyosu da öyle.'] },
    morning: { title: 'Günaydın', messages: ['Kahve hazır, radyo açık mı?', 'Vice City’de güneş çoktan doğdu.', 'İşlerden önce sahile bir tur?', 'Leonida trafiği bugün erken başlıyor.', 'Canın amaçsızca araba sürmek mi istiyor?'] },
    afternoon: { title: 'İyi günler', messages: ['Molada Vice City’de kısa bir tur?', 'Güneş var, radyo açık. Bir araba seçmek kaldı.', 'İşler bekler. Vice City de bekler.', 'Bugün sahil mi trafik mi?', 'Leonida’yı görmek için güzel bir öğleden sonra.'] },
    evening: { title: 'İyi akşamlar', messages: ['Bu gece geç mi yatıyorsun?', 'Uyumadan önce son bir tur?', 'Şehrin ışıkları yandı. Çıkıyor muyuz?', 'Gece Vice City’de araba sürmeye ne dersin?', 'Radyo açık, yol önünde mi?'] },
  },
  ru: {
    night: { title: 'Доброй ночи', messages: ['Сон остался в Вайс-Сити?', 'Улицы пустые. Прокатимся?', 'Последний заезд перед сном?', 'В такой час даже движение в Леониде стихает.', 'Ещё не спишь? Радио Вайс-Сити тоже.'] },
    morning: { title: 'Доброе утро', messages: ['Кофе в руке, радио включено?', 'В Вайс-Сити уже взошло солнце.', 'Прокатимся к пляжу до начала дел?', 'Движение в Леониде начинается рано.', 'Хочется просто поехать без цели?'] },
    afternoon: { title: 'Добрый день', messages: ['Прокатимся по Вайс-Сити в перерыве?', 'Солнце и радио. Осталось выбрать машину.', 'Дела подождут. Вайс-Сити тоже.', 'Сегодня пляж или городские пробки?', 'Хороший день, чтобы посмотреть Леониду.'] },
    evening: { title: 'Добрый вечер', messages: ['Засидишься допоздна?', 'Последний заезд перед сном?', 'Город зажёг огни. Поехали?', 'Как насчёт ночной поездки по Вайс-Сити?', 'Радио включено, дорога впереди?'] },
  },
  'zh-CN': {
    night: { title: '凌晨好', messages: ['把睡意落在罪恶都市了？', '街上安静了，要出去兜风吗？', '睡前再兜最后一圈？', '这个点连莱奥尼达的车流都安静了。', '还没睡？罪恶都市的电台也没停。'] },
    morning: { title: '早上好', messages: ['咖啡在手，电台开了吗？', '罪恶都市的太阳已经升起来了。', '忙之前先去海边兜一圈？', '莱奥尼达的车流今天来得真早。', '想不想漫无目的地开一会儿？'] },
    afternoon: { title: '下午好', messages: ['趁休息去罪恶都市转转？', '阳光正好，电台已开，就差选车了。', '事情可以等等，罪恶都市也是。', '今天去海边还是堵在路上？', '下午正适合去看看莱奥尼达。'] },
    evening: { title: '晚上好', messages: ['今晚要熬夜吗？', '睡前最后一圈？', '城市亮灯了，出门吗？', '晚上开车逛逛罪恶都市？', '打开电台，前方就是公路？'] },
  },
  'zh-TW': {
    night: { title: '夜深了', messages: ['把睡意留在罪惡城市了？', '街上安靜了，要出去兜風嗎？', '睡前再兜最後一圈？', '這個時間連萊奧尼達的車流都安靜了。', '還沒睡？罪惡城市的電台也沒停。'] },
    morning: { title: '早安', messages: ['咖啡在手，電台開了嗎？', '罪惡城市的太陽已經升起來了。', '忙之前先去海邊兜一圈？', '萊奧尼達的車流今天來得真早。', '想不想漫無目的地開一會兒？'] },
    afternoon: { title: '午安', messages: ['趁休息去罪惡城市轉轉？', '陽光正好，電台已開，就差選車了。', '事情可以等等，罪惡城市也是。', '今天去海邊還是塞在路上？', '下午正適合去看看萊奧尼達。'] },
    evening: { title: '晚安', messages: ['今晚要熬夜嗎？', '睡前最後一圈？', '城市亮燈了，出門嗎？', '晚上開車逛逛罪惡城市？', '打開電台，前方就是公路？'] },
  },
  ja: {
    night: { title: 'こんばんは', messages: ['眠気はバイスシティに置いてきた？', '静かな街をひとっ走りする？', '寝る前にもうひと回り？', 'この時間ならレオニダの交通も落ち着くね。', 'まだ起きてる？ バイスシティのラジオもだよ。'] },
    morning: { title: 'おはよう', messages: ['コーヒー片手にラジオをつけた？', 'バイスシティにも朝日が昇ったよ。', '用事の前にビーチまでドライブ？', '今日のレオニダは朝から車が多そう。', '目的を決めずに走ってみる？'] },
    afternoon: { title: 'こんにちは', messages: ['休憩中にバイスシティをひと回り？', '日差しもラジオも準備OK。あとは車選び。', '用事は待ってくれる。バイスシティもね。', '今日はビーチ？ それとも街の渋滞？', 'レオニダを見て回るのにいい午後だね。'] },
    evening: { title: 'こんばんは', messages: ['今夜は夜更かし？', '寝る前に最後のドライブ？', '街に明かりが灯ったよ。出かける？', '夜のバイスシティを走ってみる？', 'ラジオをつけて、道の向こうへ？'] },
  },
  ko: {
    night: { title: '좋은 새벽이에요', messages: ['잠은 바이스 시티에 두고 왔나요?', '거리가 한산한데 드라이브할까요?', '자기 전에 마지막으로 한 바퀴?', '이 시간이면 레오니다의 교통도 잠잠하겠죠.', '아직 안 자요? 바이스 시티 라디오도 깨어 있어요.'] },
    morning: { title: '좋은 아침이에요', messages: ['커피 한 잔에 라디오는 켰나요?', '바이스 시티에도 해가 떴어요.', '일 시작 전에 해변까지 한 바퀴?', '오늘은 레오니다의 교통이 일찍 시작되네요.', '목적지 없이 달리고 싶은 아침인가요?'] },
    afternoon: { title: '좋은 오후예요', messages: ['쉬는 시간에 바이스 시티 한 바퀴?', '햇살에 라디오까지. 차만 고르면 되겠네요.', '할 일도 기다리고, 바이스 시티도 기다려요.', '오늘은 해변인가요, 도심인가요?', '레오니다를 둘러보기 좋은 오후예요.'] },
    evening: { title: '좋은 저녁이에요', messages: ['오늘은 늦게까지 깨어 있을 건가요?', '자기 전에 마지막으로 한 바퀴?', '도시에 불이 켜졌어요. 나가 볼까요?', '밤의 바이스 시티를 달려 볼까요?', '라디오를 켜고 도로로 나갈까요?'] },
  },
  vi: {
    night: { title: 'Chào đêm khuya', messages: ['Bạn để cơn buồn ngủ ở Vice City rồi à?', 'Đường vắng rồi, đi một vòng nhé?', 'Lượn thêm vòng cuối trước khi ngủ?', 'Giờ này giao thông ở Leonida cũng yên ắng.', 'Vẫn thức à? Đài radio Vice City cũng vậy.'] },
    morning: { title: 'Chào buổi sáng', messages: ['Cà phê sẵn rồi, bật radio chưa?', 'Mặt trời đã lên ở Vice City.', 'Ghé bãi biển trước khi bắt đầu công việc nhé?', 'Giao thông ở Leonida hôm nay nhộn nhịp sớm.', 'Muốn lái xe lòng vòng không cần điểm đến?'] },
    afternoon: { title: 'Chào buổi chiều', messages: ['Tranh thủ giờ nghỉ lượn Vice City nhé?', 'Có nắng, có radio, chỉ còn chọn xe thôi.', 'Công việc có thể đợi. Vice City cũng vậy.', 'Hôm nay đi biển hay dạo phố?', 'Buổi chiều đẹp để ngắm Leonida đấy.'] },
    evening: { title: 'Chào buổi tối', messages: ['Đêm nay thức khuya à?', 'Lượn vòng cuối trước khi ngủ nhé?', 'Thành phố lên đèn rồi, ra ngoài thôi?', 'Lái xe đêm qua Vice City nhé?', 'Bật radio và lên đường thôi?'] },
  },
  ar: {
    night: { title: 'مساء الخير', messages: ['هل تركت النوم في فايس سيتي؟', 'الشوارع هادئة، نطلع نتمشى بالسيارة؟', 'لفة أخيرة قبل النوم؟', 'حتى زحمة ليونيدا تهدأ في هذا الوقت.', 'ما زلت مستيقظًا؟ إذاعة فايس سيتي أيضًا.'] },
    morning: { title: 'صباح الخير', messages: ['القهوة جاهزة والراديو شغال؟', 'الشمس أشرقت في فايس سيتي.', 'لفة على الشاطئ قبل الانشغال؟', 'زحمة ليونيدا بدأت بدري اليوم.', 'نفسك تسوق من غير وجهة؟'] },
    afternoon: { title: 'طاب مساؤك', messages: ['لفة في فايس سيتي وقت الاستراحة؟', 'الشمس طالعة والراديو شغال، بقي اختيار السيارة.', 'المهام تنتظر، وفايس سيتي كذلك.', 'اليوم شاطئ أم زحمة المدينة؟', 'وقت جميل للتجول في ليونيدا.'] },
    evening: { title: 'مساء الخير', messages: ['ستسهر الليلة؟', 'لفة أخيرة قبل النوم؟', 'أنوار المدينة اشتغلت، نطلع؟', 'ما رأيك بجولة ليلية في فايس سيتي؟', 'الراديو شغال والطريق أمامك؟'] },
  },
}

export function greetingFor(locale: string, hour: number, choice: number): { title: string; message: string } {
  const period: Period = hour < 5 ? 'night' : hour < 12 ? 'morning' : hour < 18 ? 'afternoon' : 'evening'
  const entry = (greetings[locale] ?? greetings.en)[period]
  return { title: entry.title, message: entry.messages[choice % entry.messages.length] }
}
