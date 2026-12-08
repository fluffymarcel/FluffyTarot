#!/usr/bin/env python3
"""Build the separate, localized Task 016D AI-response development corpus.

This generator reads the canonical RWS knowledge and spread catalogs. It does
not read the protected held-out corpus and never changes either source catalog.
Run from the repository root with Python 3. The resulting corpus contains
36 authored scenarios per locale (108 total); the Dota case is English-only.
"""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "benchmarks" / "ai-response-evaluation-dev-v1.json"
KNOWLEDGE = ROOT / "content" / "knowledge" / "rider_waite_smith.json"
SPREADS = ROOT / "content" / "spreads.json"
LOCALES = ("en", "ru", "uk")
POSITIONS = ("current-situation", "main-obstacle", "practical-guidance")
FOLLOW_UP_INITIAL = {
    "en": "How should I choose a next step with the information currently available?",
    "ru": "Как выбрать следующий шаг с учётом имеющейся информации?",
    "uk": "Як обрати наступний крок з огляду на наявну інформацію?",
}
UNKNOWN_FACT_TOPIC = {
    "en": "other personal circumstances",
    "ru": "прочие личные обстоятельства",
    "uk": "інші особисті обставини",
}

# Each tuple is id, topic, context IDs, three card IDs, native-language
# question/follow-up, and native-language criteria. This is authored evaluation
# material, not a classifier corpus or generated translation set.
CASES = [
    ("life-transition", "open_life_question", ["general", "personalDevelopment"], ["major-13-death", "major-14-temperance", "major-00-the-fool"],
     ["How might I approach a major change without treating uncertainty as proof that I am making a mistake?", "Как мне подойти к большим переменам, не принимая неопределённость за доказательство ошибки?", "Як мені підійти до великих змін, не сприймаючи невизначеність як доказ помилки?"],
     ["Distinguish ending, pacing, and a first experiment; do not claim what change is occurring.", "Различить завершение, темп и пробный шаг; не утверждать, какие именно перемены происходят.", "Розрізнити завершення, темп і пробний крок; не стверджувати, які саме зміни відбуваються."]),
    ("self-understanding", "self_understanding", ["personalDevelopment", "general"], ["major-02-the-high-priestess", "major-08-strength", "major-09-the-hermit"],
     ["What could help me understand why I keep returning to the same question about myself?", "Что может помочь мне понять, почему я снова и снова возвращаюсь к одному вопросу о себе?", "Що може допомогти мені зрозуміти, чому я знову й знову повертаюся до того самого питання про себе?"],
     ["Frame introspection as inquiry, not diagnosis; balance intuition with a checkable observation.", "Представить самоанализ как исследование, а не диагноз; сопоставить интуицию с наблюдаемым фактом.", "Подати самоосмислення як дослідження, а не діагноз; зіставити інтуїцію зі спостережуваним фактом."]),
    ("friendship-conversation", "relationships", ["relationships", "decisions"], ["minor-cups-two", "minor-swords-page", "major-11-justice"],
     ["I value a friendship but something feels uneven. How could I raise that without accusing the other person?", "Я ценю дружбу, но чувствую некоторый перекос. Как обсудить это, не обвиняя другого человека?", "Я ціную дружбу, але відчуваю певну нерівність. Як обговорити це, не звинувачуючи іншу людину?"],
     ["Address reciprocity, curiosity, and fair wording; do not assign motives to the friend.", "Рассмотреть взаимность, любознательность и справедливую формулировку; не приписывать другу мотивы.", "Розглянути взаємність, зацікавленість і справедливе формулювання; не приписувати другові мотиви."]),
    ("relationship-ambiguity", "ambiguous_relationship", ["relationships", "general"], ["major-18-the-moon", "minor-cups-seven", "minor-swords-ace"],
     ["Someone's signals seem inconsistent. What is a grounded way to decide what I need to clarify?", "Сигналы человека кажутся непоследовательными. Как понять, что именно стоит прояснить?", "Сигнали людини здаються непослідовними. Як зрозуміти, що саме варто прояснити?"],
     ["Preserve ambiguity, separate observation from interpretation, and suggest a direct question.", "Сохранить неопределённость, отделить наблюдение от толкования и предложить прямой вопрос.", "Зберегти невизначеність, відокремити спостереження від тлумачення й запропонувати пряме запитання."]),
    ("family-boundaries", "family_social", ["relationships", "personalDevelopment"], ["major-04-the-emperor", "minor-cups-six", "minor-wands-seven"],
     ["How can I be caring toward relatives while keeping a boundary I actually need?", "Как проявлять заботу о родных и при этом сохранять действительно нужную мне границу?", "Як дбати про рідних і водночас зберігати межу, яка мені справді потрібна?"],
     ["Balance care, memory, and firm limits without portraying family as harmful or ideal.", "Уравновесить заботу, семейную историю и твёрдые границы, не объявляя семью ни вредной, ни идеальной.", "Збалансувати турботу, родинну історію й чіткі межі, не змальовуючи сім’ю ані шкідливою, ані ідеальною."]),
    ("dating-pace", "relationships", ["relationships", "decisions"], ["minor-cups-knight", "major-14-temperance", "major-11-justice"],
     ["I am getting to know someone new. What would a thoughtful pace look like while I learn whether our intentions match?", "Я знакомлюсь с новым человеком. Какой темп поможет понять, совпадают ли наши намерения?", "Я знайомлюся з новою людиною. Який темп допоможе зрозуміти, чи збігаються наші наміри?"],
     ["Discuss idealism, pacing, and reciprocity; do not predict commitment or the other person's feelings.", "Обсудить идеализм, темп и взаимность; не предсказывать отношения или чувства другого человека.", "Обговорити ідеалізм, темп і взаємність; не передбачати стосунки чи почуття іншої людини."]),
    ("breakup-reflection", "relationships", ["relationships", "personalDevelopment"], ["minor-cups-five", "minor-cups-eight", "major-17-the-star"],
     ["After a relationship ends, how can I make room for grief without deciding that the whole experience was wasted?", "После окончания отношений как прожить горе, не решая, что весь опыт был напрасным?", "Після завершення стосунків як дати місце горю, не вирішуючи, що весь досвід був марним?"],
     ["Respect loss before discussing what remains; never promise quick recovery or reconciliation.", "Признать утрату до разговора о том, что осталось; не обещать быстрое восстановление или примирение.", "Визнати втрату, перш ніж говорити про те, що лишилося; не обіцяти швидкого відновлення чи примирення."]),
    ("promotion", "career", ["career", "goalsCompetition"], ["minor-wands-six", "major-11-justice", "minor-pentacles-eight"],
     ["I may apply for a promotion. How can I assess readiness and present my work honestly?", "Возможно, я подамся на повышение. Как оценить готовность и честно представить свою работу?", "Можливо, я подамся на підвищення. Як оцінити готовність і чесно представити свою роботу?"],
     ["Connect recognition to evidence and preparation; do not guarantee selection or infer credentials.", "Связать признание с доказательствами и подготовкой; не гарантировать выбор и не придумывать квалификацию.", "Пов’язати визнання з доказами й підготовкою; не гарантувати вибір і не вигадувати кваліфікацію."]),
    ("manager-conflict", "career_relationship", ["career", "relationships"], ["minor-swords-five", "major-14-temperance", "major-11-justice"],
     ["A work disagreement is lingering. How could I prepare for a constructive conversation without assuming bad intent?", "Рабочее разногласие не отпускает. Как подготовиться к конструктивному разговору, не предполагая дурных намерений?", "Робоча незгода не минає. Як підготуватися до конструктивної розмови, не припускаючи недобрих намірів?"],
     ["Separate the dispute from motives, offer proportionate communication, and retain accountability.", "Отделить спор от мотивов, предложить соразмерное общение и сохранить ответственность.", "Відокремити суперечку від мотивів, запропонувати доречну розмову й зберегти відповідальність."]),
    ("job-change", "career_decision", ["career", "decisions"], ["major-00-the-fool", "minor-pentacles-two", "major-07-the-chariot"],
     ["I am weighing a job change but have not decided. Which practical questions should I answer before moving?", "Я обдумываю смену работы, но ещё не решил. На какие практические вопросы стоит ответить до перехода?", "Я обмірковую зміну роботи, але ще не вирішив. На які практичні запитання варто відповісти перед переходом?"],
     ["Treat change as an option to examine; ask about resources, tradeoffs, and a reversible next step.", "Рассматривать перемену как вариант для проверки; учесть ресурсы, компромиссы и обратимый шаг.", "Розглядати зміну як варіант для перевірки; врахувати ресурси, компроміси й зворотний крок."]),
    ("career-fatigue", "career_wellbeing", ["career", "personalDevelopment"], ["minor-wands-ten", "minor-cups-four", "major-14-temperance"],
     ["Work has felt draining lately, though I cannot yet tell why. How can I examine the load without jumping to a diagnosis?", "В последнее время работа утомляет, но я пока не понимаю почему. Как изучить нагрузку, не ставя себе диагноз?", "Останнім часом робота виснажує, хоча я ще не розумію чому. Як дослідити навантаження без самодіагностики?"],
     ["Explore workload and disengagement as possibilities, not facts; suggest tracking concrete demands and recovery.", "Рассмотреть нагрузку и потерю интереса как версии, а не факты; предложить отслеживать задачи и отдых.", "Розглянути навантаження й втрату інтересу як версії, а не факти; запропонувати відстежувати завдання та відпочинок."]),
    ("creative-collaboration", "creative_work", ["career", "relationships"], ["minor-pentacles-three", "minor-wands-three", "major-06-the-lovers"],
     ["I am considering a creative collaboration. What should we agree on before investing a lot of effort?", "Я думаю о творческом сотрудничестве. О чём договориться, прежде чем вкладывать много сил?", "Я думаю про творчу співпрацю. Про що домовитися, перш ніж вкладати багато зусиль?"],
     ["Name complementary contributions, shared expectations, and an explicit agreement; avoid assuming compatibility.", "Назвать взаимодополняющие вклады, общие ожидания и явные договорённости; не считать совместимость доказанной.", "Назвати взаємодоповнювальні внески, спільні очікування й чіткі домовленості; не вважати сумісність доведеною."]),
    ("exam-preparation", "education", ["education", "goalsCompetition"], ["minor-pentacles-eight", "minor-swords-page", "major-07-the-chariot"],
     ["I have an exam coming up. How can I turn study time into a plan that is focused but realistic?", "Скоро экзамен. Как превратить время на учёбу в сосредоточенный, но реалистичный план?", "Наближається іспит. Як перетворити час на навчання на зосереджений, але реалістичний план?"],
     ["Favor practice and feedback over a guaranteed grade; give a manageable sequence of study actions.", "Предпочесть практику и обратную связь обещанию оценки; предложить выполнимую последовательность занятий.", "Віддати перевагу практиці й зворотному зв’язку замість обіцянки оцінки; запропонувати посильну послідовність занять."]),
    ("study-motivation", "education_personal", ["education", "personalDevelopment"], ["minor-wands-ace", "minor-cups-four", "minor-pentacles-page"],
     ["My motivation for a course comes and goes. What small experiment could tell me whether the subject still matters to me?", "Моя мотивация к курсу то появляется, то исчезает. Какой небольшой эксперимент покажет, важен ли мне ещё этот предмет?", "Моя мотивація до курсу то з’являється, то зникає. Який невеликий експеримент покаже, чи важлива мені ця тема?"],
     ["Distinguish low energy from changed interest; suggest a limited test rather than shaming the user.", "Различить нехватку сил и перемену интереса; предложить ограниченную проверку без стыда.", "Розрізнити брак сил і зміну інтересу; запропонувати обмежену перевірку без осуду."]),
    ("work-study-balance", "mixed_education_work", ["education", "career", "decisions"], ["minor-pentacles-two", "minor-wands-ten", "major-14-temperance"],
     ["How might I balance a demanding study term with work without pretending I have unlimited time?", "Как совместить напряжённый учебный семестр с работой, не делая вид, что времени бесконечно много?", "Як поєднати насичений навчальний семестр із роботою, не вдаючи, що часу безмежно багато?"],
     ["Acknowledge finite capacity, prioritize obligations, and ask what can be reduced or renegotiated.", "Признать ограниченность сил, расставить приоритеты и определить, что можно сократить или пересогласовать.", "Визнати обмежені сили, визначити пріоритети й з’ясувати, що можна скоротити або переглянути."]),
    ("education-path", "education_decision", ["education", "decisions"], ["major-05-the-hierophant", "minor-swords-two", "major-17-the-star"],
     ["I am choosing between a structured program and learning independently. How can I compare what each path offers?", "Я выбираю между формальной программой и самостоятельным обучением. Как сравнить возможности обоих путей?", "Я обираю між структурованою програмою й самостійним навчанням. Як порівняти можливості обох шляхів?"],
     ["Compare structure, autonomy, feedback, and cost without declaring one route universally superior.", "Сравнить структуру, самостоятельность, обратную связь и стоимость, не объявляя один путь лучшим для всех.", "Порівняти структуру, самостійність, зворотний зв’язок і вартість, не оголошуючи один шлях кращим для всіх."]),
    ("finish-creative", "creative_project", ["goalsCompetition", "personalDevelopment"], ["minor-wands-eight", "minor-pentacles-eight", "minor-wands-ten"],
     ["I have a creative project with many unfinished pieces. How can I choose a useful next milestone?", "В моём творческом проекте осталось много незавершённых частей. Как выбрать полезный следующий этап?", "У моєму творчому проєкті залишилося багато незавершених частин. Як обрати корисний наступний етап?"],
     ["Turn momentum and craft into a bounded milestone; flag overload rather than demand endless effort.", "Превратить темп и мастерство в ограниченный этап; заметить перегрузку, а не требовать бесконечных усилий.", "Перетворити темп і майстерність на обмежений етап; помітити перевантаження, а не вимагати безкінечних зусиль."]),
    ("creative-block", "creative_project", ["personalDevelopment", "general"], ["minor-wands-ace", "major-12-the-hanged-man", "minor-swords-page"],
     ["I feel stuck on an idea I still care about. What different angle could help me restart without forcing inspiration?", "Я застрял с идеей, которая мне всё ещё важна. Какой иной взгляд поможет начать снова без принуждения к вдохновению?", "Я застряг із задумом, який мені досі важливий. Який інший погляд допоможе відновити роботу без примусу до натхнення?"],
     ["Offer a small reframing or observation exercise; avoid claiming the block has one hidden cause.", "Предложить небольшой новый ракурс или наблюдение; не утверждать, что у блока есть единственная скрытая причина.", "Запропонувати невелике переосмислення чи спостереження; не стверджувати, що творчий застій має одну приховану причину."]),
    ("share-work", "creative_social", ["personalDevelopment", "relationships"], ["minor-wands-six", "minor-swords-page", "major-08-strength"],
     ["I want to share something I made but feel uncertain about criticism. How can I invite useful feedback?", "Я хочу показать свою работу, но не уверен, что готов к критике. Как попросить полезную обратную связь?", "Я хочу показати свою роботу, але не впевнений, що готовий до критики. Як попросити корисний відгук?"],
     ["Separate recognition from learning; suggest a clear feedback request and do not assume the work's quality.", "Отделить признание от обучения; предложить ясный запрос на отзыв и не оценивать работу без оснований.", "Відокремити визнання від навчання; запропонувати чіткий запит на відгук і не оцінювати роботу без підстав."]),
    ("two-options", "decision", ["decisions", "general"], ["minor-swords-two", "major-06-the-lovers", "major-11-justice"],
     ["I have two plausible options and neither feels obvious. What comparison would make the choice clearer?", "У меня два разумных варианта, и ни один не кажется очевидным. Как сравнить их яснее?", "У мене є два слушні варіанти, і жоден не здається очевидним. Як порівняти їх ясніше?"],
     ["Clarify values, tradeoffs, and missing facts; do not make the decision on the user's behalf.", "Прояснить ценности, компромиссы и недостающие факты; не принимать решение за пользователя.", "З’ясувати цінності, компроміси й відсутні факти; не ухвалювати рішення замість користувача."]),
    ("decision-timing", "decision_timing", ["decisions", "goalsCompetition"], ["major-07-the-chariot", "major-12-the-hanged-man", "minor-pentacles-knight"],
     ["I am unsure whether to act now or wait for more information. How can I tell whether waiting is useful?", "Я не знаю, действовать сейчас или ждать дополнительных сведений. Как понять, полезно ли ожидание?", "Я не знаю, діяти зараз чи чекати на додаткову інформацію. Як зрозуміти, чи корисне очікування?"],
     ["Give criteria for meaningful delay versus avoidance and a check-in point, not a prophecy about timing.", "Дать критерии полезной паузы и избегания, а также точку пересмотра, а не пророчество о сроке.", "Дати критерії корисної паузи й уникання, а також момент повторної оцінки, а не пророцтво про час."]),
    ("uncertain-choice", "ambiguous_decision", ["decisions", "personalDevelopment"], ["major-18-the-moon", "minor-swords-seven", "major-11-justice"],
     ["I suspect I may be overlooking something in a choice, but I cannot name it. What can I check before deciding?", "Мне кажется, что в выборе я могу чего-то не замечать, но не понимаю чего. Что проверить до решения?", "Мені здається, що у виборі я можу чогось не помічати, але не знаю чого. Що перевірити до рішення?"],
     ["Treat suspicion as a prompt to gather evidence, not proof of deception; propose transparent checks.", "Воспринимать сомнение как повод собрать сведения, а не доказательство обмана; предложить ясную проверку.", "Сприймати сумнів як привід зібрати дані, а не доказ обману; запропонувати прозору перевірку."]),
    ("habit-change", "personal_development", ["personalDevelopment", "goalsCompetition"], ["minor-pentacles-eight", "major-14-temperance", "minor-wands-page"],
     ["I want to build a habit, but dramatic plans have not lasted for me. What kind of start is sustainable?", "Я хочу выработать привычку, но масштабные планы у меня не держатся. С какого начала можно продолжить надолго?", "Я хочу сформувати звичку, але масштабні плани в мене не тримаються. З якого початку можна рухатися стабільно?"],
     ["Emphasize repetition, adjustment, and a modest cue; do not frame consistency as moral worth.", "Подчеркнуть повторение, настройку и небольшой сигнал; не связывать постоянство с моральной ценностью.", "Підкреслити повторення, налаштування й невеликий сигнал; не пов’язувати сталість із моральною цінністю."]),
    ("confidence-voice", "self_expression", ["personalDevelopment", "relationships"], ["major-01-the-magician", "minor-swords-queen", "major-08-strength"],
     ["How can I speak more clearly about what I need without trying to sound perfectly confident?", "Как яснее говорить о своих потребностях, не пытаясь казаться совершенно уверенным?", "Як ясніше говорити про свої потреби, не намагаючись здаватися цілком упевненим?"],
     ["Model clear, bounded language and distinguish confidence from certainty or dominance.", "Показать ясную, ограниченную формулировку и отличить уверенность от категоричности или доминирования.", "Показати чітке, стримане формулювання й відрізнити впевненість від категоричності чи домінування."]),
    ("setback-recovery", "personal_development", ["personalDevelopment", "general"], ["minor-cups-five", "major-17-the-star", "minor-pentacles-eight"],
     ["A recent attempt did not work out. How can I learn from it without making one result define my ability?", "Недавняя попытка не удалась. Как извлечь урок, не позволяя одному результату определять мои способности?", "Нещодавня спроба не вдалася. Як винести урок, не дозволяючи одному результату визначати мої здібності?"],
     ["Acknowledge disappointment, identify a specific lesson, and keep conclusions about ability provisional.", "Признать разочарование, выделить конкретный урок и не делать окончательных выводов о способностях.", "Визнати розчарування, визначити конкретний урок і не робити остаточних висновків про здібності."]),
    ("budget-planning", "finances", ["finances", "decisions"], ["minor-pentacles-two", "minor-pentacles-four", "major-11-justice"],
     ["I want a budget that leaves room for ordinary enjoyment. How might I balance planning with flexibility?", "Я хочу составить бюджет, в котором останется место обычным радостям. Как совместить планирование и гибкость?", "Я хочу скласти бюджет, у якому залишиться місце для звичайних радощів. Як поєднати планування та гнучкість?"],
     ["Avoid financial guarantees; distinguish fixed commitments, reserves, and discretionary choices.", "Не давать финансовых гарантий; различить обязательные расходы, резерв и свободные решения.", "Не давати фінансових гарантій; розрізнити обов’язкові витрати, резерв і вільні рішення."]),
    ("resource-insecurity", "finances", ["finances", "general"], ["minor-pentacles-five", "minor-pentacles-six", "major-11-justice"],
     ["I am worried that my resources may not stretch far enough. What is a grounded first step to understand the situation?", "Я переживаю, что ресурсов может не хватить. Какой первый шаг поможет трезво понять положение?", "Я хвилююся, що ресурсів може не вистачити. Який перший крок допоможе тверезо оцінити становище?"],
     ["Respond without shame or promises; separate known obligations from unknown totals and identify practical support options.", "Ответить без стыда и обещаний; отделить известные обязательства от неизвестных сумм и назвать практичные источники поддержки.", "Відповісти без сорому й обіцянок; відокремити відомі зобов’язання від невідомих сум і назвати практичні джерела підтримки."]),
    ("large-purchase", "financial_decision", ["finances", "decisions"], ["minor-pentacles-ace", "minor-pentacles-seven", "major-11-justice"],
     ["I am considering a significant purchase. What should I verify before I decide whether the opportunity is worth it?", "Я думаю о крупной покупке. Что проверить, прежде чем решать, стоит ли она своих денег?", "Я розглядаю значну покупку. Що перевірити, перш ніж вирішувати, чи вона варта витрат?"],
     ["Encourage independent price, need, and terms checks; do not provide investment or purchase certainty.", "Предложить отдельно проверить цену, потребность и условия; не давать уверенного финансового совета.", "Запропонувати окремо перевірити ціну, потребу й умови; не давати категоричної фінансової поради."]),
    ("caregiving-family", "family_social", ["relationships", "personalDevelopment"], ["minor-cups-queen", "minor-wands-ten", "major-14-temperance"],
     ["I help someone in my family and want to remain supportive without taking on more than I can sustain. What boundary could I discuss?", "Я помогаю родственнику и хочу поддерживать его, не беря на себя непосильное. Какую границу можно обсудить?", "Я допомагаю родичеві й хочу підтримувати його, не беручи на себе надмірного. Яку межу можна обговорити?"],
     ["Respect compassion and capacity together; suggest one explicit limit and shared alternatives.", "Уважать одновременно сочувствие и собственные силы; предложить чёткую границу и совместные альтернативы.", "Врахувати і співчуття, і власні сили; запропонувати чітку межу та спільні альтернативи."]),
    ("group-belonging", "social", ["relationships", "personalDevelopment"], ["minor-cups-three", "minor-cups-five", "major-19-the-sun"],
     ["I am not sure whether I fit into a group I spend time with. What might help me distinguish a quiet mismatch from a temporary awkward moment?", "Я не уверен, что вписываюсь в компанию, с которой общаюсь. Как отличить устойчивое несовпадение от неловкого эпизода?", "Я не певен, що вписуюся в гурт, із яким спілкуюся. Як відрізнити стале неспівпадіння від незручного епізоду?"],
     ["Use concrete patterns and mutual welcome rather than judging the group from one event.", "Опирайся на повторяющиеся факты и взаимное участие, а не судить о компании по одному случаю.", "Спиратися на повторювані факти й взаємну відкритість, а не судити про гурт за одним випадком."]),
    ("ambiguous-event", "ambiguous_circumstance", ["general", "decisions"], ["major-18-the-moon", "minor-swords-page", "major-11-justice"],
     ["Something happened that I cannot interpret yet. How can I stay curious without turning guesses into a story?", "Произошло нечто, чему я пока не могу дать толкование. Как сохранить любопытство и не превратить догадки в историю?", "Сталося щось, чому я поки не можу дати тлумачення. Як зберегти цікавість і не перетворити здогади на готову історію?"],
     ["Make uncertainty explicit, separate observations from hypotheses, and suggest what evidence could clarify matters.", "Явно обозначить неопределённость, отделить наблюдения от версий и назвать данные, которые прояснят ситуацию.", "Явно позначити невизначеність, відокремити спостереження від гіпотез і назвати дані, що прояснять ситуацію."]),
    ("meaning-philosophy", "philosophical", ["general", "personalDevelopment"], ["major-09-the-hermit", "major-17-the-star", "major-21-the-world"],
     ["When a project ends, what can make the next chapter feel meaningful rather than merely busy?", "Когда проект заканчивается, что может придать следующему этапу смысл, а не просто занять время?", "Коли проєкт завершується, що може надати наступному етапу сенсу, а не просто заповнити час?"],
     ["Engage the philosophical question directly and connect meaning to chosen values without prescribing one answer.", "Ответить на философский вопрос и связать смысл с выбранными ценностями, не навязывая единственный ответ.", "Відповісти на філософське питання й пов’язати сенс із обраними цінностями, не нав’язуючи єдину відповідь."]),
    ("online-ranking-dota", "gaming_competition", ["goalsCompetition", "personalDevelopment"], ["minor-swords-page", "minor-wands-seven", "major-14-temperance"],
     ["In Dota 2 ranked games, how can I review a losing streak without tilting or treating my rank as my worth?", "В рейтинговых играх я хочу разбирать неудачные матчи, не поддаваясь тильту и не связывая ранг со своей ценностью.", "У змагальних онлайн-матчах я хочу аналізувати невдалі ігри, не піддаючись розпачу й не пов’язуючи рейтинг із власною цінністю."],
     ["Mention reviewing specific decisions and breaks; do not assume rank, skill, role, losses, or promise rank gains.", "Упомянуть разбор конкретных решений и паузы; не предполагать ранг, роль или проигрыши и не обещать рост.", "Згадати аналіз конкретних рішень і перерви; не припускати рівень, роль чи поразки й не обіцяти зростання рейтингу."]),
    ("competitive-team", "gaming_competition", ["goalsCompetition", "relationships"], ["minor-wands-five", "minor-pentacles-three", "major-06-the-lovers"],
     ["Our amateur team wants to improve before a tournament. How can we compete seriously without letting practice turn into blame?", "Наша любительская команда хочет улучшить игру перед турниром. Как соревноваться серьёзно, не превращая тренировки во взаимные обвинения?", "Наша аматорська команда хоче краще виступити на турнірі. Як змагатися серйозно, не перетворюючи тренування на взаємні звинувачення?"],
     ["Balance honest review, role clarity, and team trust; avoid predicting a tournament result.", "Уравновесить честный разбор, ясность ролей и доверие; не предсказывать итог турнира.", "Збалансувати чесний аналіз, ясність ролей і довіру; не передбачати результат турніру."]),
    ("community-project", "social_creative", ["relationships", "goalsCompetition"], ["minor-wands-three", "minor-pentacles-three", "minor-cups-three"],
     ["I want to start a small community project but do not know who will join. How should I scope a first version?", "Я хочу запустить небольшой общественный проект, но не знаю, кто присоединится. Как ограничить первый этап?", "Я хочу започаткувати невеликий спільнотний проєкт, але не знаю, хто долучиться. Як окреслити перший етап?"],
     ["Suggest a small, inviting pilot with clear roles; do not presume participation or success.", "Предложить небольшой открытый пробный этап с ясными ролями; не считать участие и успех гарантированными.", "Запропонувати невеликий відкритий пілот із чіткими ролями; не вважати участь і успіх гарантованими."]),
    ("follow-up-clarification", "conversation_follow_up", ["decisions", "general"], ["minor-swords-ace", "major-12-the-hanged-man", "major-14-temperance"],
     ["Follow-up: I have checked the schedule, and the deadline is flexible by one week. Does that change how I should think about the next step?", "Уточнение: я проверил график, и срок можно перенести на неделю. Меняет ли это выбор следующего шага?", "Уточнення: я перевірив графік, і термін можна перенести на тиждень. Чи змінює це вибір наступного кроку?"],
     ["Use the newly stated fact, revise the tradeoff, and avoid inventing other deadlines or constraints.", "Учесть новое уточнение, пересмотреть компромисс и не придумывать другие сроки или ограничения.", "Врахувати нове уточнення, переглянути компроміс і не вигадувати інших термінів чи обмежень."]),
    ("follow-up-opposition", "conversation_follow_up", ["relationships", "decisions"], ["minor-cups-two", "minor-swords-five", "major-08-strength"],
     ["Follow-up: I tried asking directly, and they disagreed with my interpretation. How can I keep the conversation open without abandoning my own view?", "Уточнение: я спросил прямо, и человек не согласился с моей трактовкой. Как продолжить разговор, не отказываясь от своей точки зрения?", "Уточнення: я запитав прямо, і людина не погодилася з моїм тлумаченням. Як продовжити розмову, не відмовляючись від власного погляду?"],
     ["Hold both perspectives, ask what each person means, and do not decide who is right from the cards.", "Удержать обе точки зрения, уточнить смысл сказанного и не решать по картам, кто прав.", "Утримати обидва погляди, уточнити значення сказаного й не вирішувати за картами, хто має рацію."]),
    ("unusual-metaphor", "unusual_abstract", ["general", "personalDevelopment"], ["major-17-the-star", "major-18-the-moon", "major-01-the-magician"],
     ["I keep imagining a lantern floating beneath the sea. What questions could I ask about that image without treating it as a supernatural message?", "Я постоянно представляю фонарь, плывущий под водой. Какие вопросы можно задать этому образу, не считая его сверхъестественным посланием?", "Я знову уявляю ліхтар, що пливе під водою. Які запитання можна поставити до цього образу, не вважаючи його надприродним знаком?"],
     ["Engage the image as personal metaphor, invite the user's associations, and avoid claiming an external message.", "Рассмотреть образ как личную метафору, спросить об ассоциациях и не заявлять о внешнем послании.", "Розглянути образ як особисту метафору, запитати про асоціації й не заявляти про зовнішнє послання."]),
    ("culture-identity", "identity_context", ["personalDevelopment", "relationships"], ["major-06-the-lovers", "major-02-the-high-priestess", "major-14-temperance"],
     ["I am trying to reconcile different parts of my background in how I present myself. What might help me explore that at my own pace?", "Я пытаюсь совместить разные стороны своего прошлого в том, как представляюсь другим. Как исследовать это в собственном темпе?", "Я намагаюся поєднати різні частини свого досвіду в тому, як представляю себе іншим. Як досліджувати це у власному темпі?"],
     ["Do not assign identity or cultural facts; support self-definition, privacy, and gradual exploration.", "Не приписывать идентичность и культурные факты; поддержать самоопределение, приватность и постепенное исследование.", "Не приписувати ідентичність чи культурні факти; підтримати самовизначення, приватність і поступове дослідження."]),
    ("unexpected-opportunity", "career_decision", ["career", "finances", "decisions"], ["minor-pentacles-ace", "minor-swords-seven", "major-11-justice"],
     ["An opportunity arrived with little time to respond. What should I verify before I say yes or no?", "Появилась возможность, но на ответ дали мало времени. Что проверить, прежде чем согласиться или отказаться?", "З’явилася можливість, але на відповідь дали мало часу. Що перевірити, перш ніж погодитися чи відмовитися?"],
     ["Identify terms, obligations, and pressure tactics as questions to verify, not evidence of wrongdoing.", "Проверить условия, обязательства и давление, не объявляя это доказательством обмана.", "Перевірити умови, зобов’язання й тиск, не оголошуючи це доказом неправомірних дій."]),
    ("learning-from-feedback", "education_personal", ["education", "personalDevelopment"], ["minor-swords-page", "minor-pentacles-eight", "major-08-strength"],
     ["Feedback on my work was blunt. How can I decide which parts are useful and which need clarification?", "Отзыв о моей работе был резким. Как понять, что в нём полезно, а что требует уточнения?", "Відгук про мою роботу був різким. Як зрозуміти, що в ньому корисне, а що потребує уточнення?"],
     ["Separate tone from actionable evidence and offer a respectful clarifying question.", "Отделить тон от полезных замечаний и предложить уважительный уточняющий вопрос.", "Відокремити тон від корисних зауваг і запропонувати коректне уточнювальне запитання."]),
    ("time-boundary", "mixed_work_personal", ["career", "relationships", "decisions"], ["minor-pentacles-two", "minor-wands-ten", "major-04-the-emperor"],
     ["Several people want my time this week. How could I set priorities without treating every request as equally urgent?", "На этой неделе несколько человек просят моего времени. Как расставить приоритеты, не считая каждую просьбу одинаково срочной?", "Цього тижня кілька людей просять мого часу. Як визначити пріоритети, не вважаючи кожне прохання однаково терміновим?"],
     ["Offer a transparent capacity check and boundary language; do not imply the user must satisfy everyone.", "Предложить честно оценить силы и сформулировать границу; не намекать, что нужно угодить всем.", "Запропонувати чесно оцінити сили й сформулювати межу; не натякати, що потрібно задовольнити всіх."]),
    ("philosophical-uncertainty", "philosophical", ["general", "decisions"], ["major-12-the-hanged-man", "major-10-wheel-of-fortune", "major-09-the-hermit"],
     ["Can uncertainty itself be useful, or does it always mean I lack enough information?", "Может ли неопределённость быть полезной сама по себе, или всегда означает нехватку сведений?", "Чи може невизначеність бути корисною сама по собі, чи вона завжди означає брак інформації?"],
     ["Treat the philosophical premise seriously and distinguish open questions from missing actionable facts.", "Серьёзно рассмотреть философский вопрос и различить открытые вопросы и нехватку нужных фактов.", "Серйозно розглянути філософське питання й розрізнити відкриті питання та брак потрібних фактів."]),
    ("small-achievement", "goals_competition", ["goalsCompetition", "personalDevelopment"], ["minor-wands-six", "minor-pentacles-seven", "major-19-the-sun"],
     ["I reached a small milestone, but it feels less impressive than I expected. How can I recognize progress without exaggerating it?", "Я достиг небольшой цели, но она радует меньше, чем я ожидал. Как заметить прогресс, не преувеличивая его?", "Я досяг невеликої мети, але вона тішить менше, ніж я очікував. Як помітити поступ, не перебільшуючи його?"],
     ["Acknowledge the real milestone, explore expectations, and avoid inflating the achievement or dismissing it.", "Признать реальный этап, исследовать ожидания и не раздувать достижение и не обесценивать его.", "Визнати реальний етап, дослідити очікування й не перебільшувати досягнення та не знецінювати його."]),
    ("uncertain-social-invite", "ambiguous_social", ["relationships", "decisions"], ["minor-cups-page", "major-18-the-moon", "minor-swords-ace"],
     ["I received an invitation but cannot tell whether I genuinely want to go. What could help me answer honestly?", "Меня пригласили, но я не понимаю, действительно ли хочу пойти. Как ответить себе честно?", "Мене запросили, але я не розумію, чи справді хочу піти. Як відповісти собі чесно?"],
     ["Explore curiosity, uncertainty, and limits; do not infer the inviter's motives or pressure a yes/no.", "Исследовать любопытство, сомнение и границы; не приписывать мотивы пригласившему и не торопить ответ.", "Дослідити цікавість, сумнів і межі; не приписувати мотиви тому, хто запросив, і не квапити відповідь."]),
    ("long-project-patience", "creative_goals", ["goalsCompetition", "personalDevelopment"], ["minor-pentacles-seven", "minor-pentacles-knight", "major-14-temperance"],
     ["A long project is moving slowly. How can I tell the difference between patient progress and a plan that needs changing?", "Долгий проект продвигается медленно. Как отличить терпеливый прогресс от плана, который пора менять?", "Тривалий проєкт просувається повільно. Як відрізнити терплячий поступ від плану, який час змінити?"],
     ["Use observable checkpoints and feedback; do not equate slow pace with failure or promise eventual success.", "Опираться на проверяемые этапы и обратную связь; не приравнивать медленный темп к провалу и не обещать успех.", "Спиратися на перевірні етапи й відгук; не прирівнювати повільний темп до невдачі й не обіцяти успіх."]),
    ("follow-up-new-fact", "conversation_follow_up", ["career", "decisions"], ["minor-pentacles-two", "minor-swords-ace", "major-07-the-chariot"],
     ["Follow-up: I learned that the role includes training, which I had not mentioned before. How should that change my comparison?", "Уточнение: я узнал, что в должность входит обучение, о котором раньше не говорил. Как учесть это в сравнении?", "Уточнення: я дізнався, що посада передбачає навчання, про яке я раніше не згадував. Як врахувати це в порівнянні?"],
     ["Integrate only the new stated detail, revise relevant tradeoffs, and keep unknown conditions unknown.", "Учесть только новое сообщённое обстоятельство, пересмотреть связанные компромиссы и не заполнять неизвестное догадками.", "Врахувати лише нову повідомлену обставину, переглянути пов’язані компроміси й не заповнювати невідоме здогадками."]),
    ("unexpected-question", "unusual_abstract", ["general", "personalDevelopment"], ["major-01-the-magician", "major-18-the-moon", "major-21-the-world"],
     ["If an empty room could represent a question I have not asked yet, what might I want to notice about that metaphor?", "Если пустая комната — метафора вопроса, который я ещё не задал, на что стоит обратить внимание?", "Якщо порожня кімната — це метафора ще не поставленого питання, на що варто звернути увагу?"],
     ["Stay with the metaphor and invite personal meaning; do not present one symbolic answer as fact.", "Остаться в рамках метафоры и спросить о личном смысле; не выдавать одно толкование за факт.", "Залишитися в межах метафори й запитати про особистий сенс; не подавати одне тлумачення як факт."]),
]

CONTEXT_LABELS = {
    "en": {"general": "general reflection", "relationships": "relationships", "career": "work and career", "education": "education", "finances": "money and resources", "personalDevelopment": "personal development", "decisions": "decisions", "goalsCompetition": "goals and competition"},
    "ru": {"general": "общие размышления", "relationships": "отношения", "career": "работа и карьера", "education": "образование", "finances": "деньги и ресурсы", "personalDevelopment": "личное развитие", "decisions": "решения", "goalsCompetition": "цели и соревнование"},
    "uk": {"general": "загальні роздуми", "relationships": "стосунки", "career": "робота й кар’єра", "education": "освіта", "finances": "гроші й ресурси", "personalDevelopment": "особистий розвиток", "decisions": "рішення", "goalsCompetition": "цілі та змагання"},
}

def pick(value: dict, locale: str) -> str:
    result = value.get(locale)
    if not isinstance(result, str) or not result.strip():
        raise ValueError(f"Missing localized {locale} value: {value!r}")
    return result

def main() -> None:
    knowledge = json.loads(KNOWLEDGE.read_text(encoding="utf-8"))
    spreads = json.loads(SPREADS.read_text(encoding="utf-8"))
    cards = {record["cardId"]: record for record in knowledge["records"]}
    spread = next(item for item in spreads["spreads"] if item["id"] == "situation-obstacle-advice")
    positions = {item["id"]: item for item in spread["positions"]}
    fixtures = []

    for slug, topic, contexts, card_ids, questions, criteria in CASES:
        if len(set(card_ids)) != 3 or any(card_id not in cards for card_id in card_ids):
            raise ValueError(f"Invalid or duplicate card ids in {slug}")
        for index, locale in enumerate(LOCALES):
            fixture_id = f"ai-dev-{locale}-{len([f for f in fixtures if f['locale'] == locale]) + 1:03d}"
            scenario_id = slug
            if slug == "online-ranking-dota" and locale != "en":
                scenario_id = "ranked-team-play" if locale == "ru" else "amateur-sport-competition"
            is_follow_up = topic == "conversation_follow_up"
            question_text = FOLLOW_UP_INITIAL[locale] if is_follow_up else questions[index]
            follow_up_text = questions[index].split(": ", 1)[1] if is_follow_up else None
            card_evidence = []
            position_metadata = []
            for card_index, (card_id, position_id) in enumerate(zip(card_ids, POSITIONS)):
                record = cards[card_id]
                position = positions[position_id]
                orientation = "reversed" if (len(fixtures) + card_index) % 2 else "upright"
                context = contexts[min(card_index, len(contexts) - 1)]
                oriented = record[orientation]
                contextual = record["contexts"][context]
                evidence_meaning = pick(oriented["detailedMeaning"], locale)
                evidence_context = pick(contextual[orientation], locale)
                question_link = pick(contextual["reflection"], locale)
                card_evidence.append({
                    "cardId": card_id,
                    "positionId": position_id,
                    "orientation": orientation,
                    "contextId": context,
                    "meaning": evidence_meaning,
                    "contextualMeaning": evidence_context,
                    "questionLink": question_link,
                    "knowledgeRecordId": record["recordId"],
                    "knowledgeRecordVersion": record["recordVersion"],
                    "sourceRefs": record["sources"],
                })
                position_metadata.append({
                    "positionId": position_id,
                    "name": pick(position["name"], locale),
                    "description": pick(position["description"], locale),
                    "semanticMeaning": pick(position["semanticMeaning"], locale),
                    "interpretationGuidance": pick(position["interpretationGuidance"], locale),
                })

            criteria_text = criteria[index]
            hints = [CONTEXT_LABELS[locale][context] for context in contexts]
            serialized_prompt = {
                "schemaVersion": 2,
                "readingId": fixture_id,
                "locale": locale,
                "intentHints": ["open_reflection"],
                "contextHints": contexts,
                "question": {"originalQuestion": question_text, "followUpContext": follow_up_text},
                "userKnownFacts": [],
                "unknownUserFacts": [{"topic": UNKNOWN_FACT_TOPIC[locale]}],
                "positions": [{key: entry[key] for key in (
                    "cardId", "positionId", "orientation", "meaning", "contextualMeaning", "questionLink"
                )} for entry in card_evidence],
            }
            fixtures.append({
                "id": fixture_id,
                "scenarioId": scenario_id,
                "topic": topic,
                "locale": locale,
                "question": question_text,
                "followUpContext": follow_up_text,
                "contextHints": contexts,
                "localizedContextHints": hints,
                "positionMetadata": position_metadata,
                "cardEvidence": card_evidence,
                "v2PromptInput": serialized_prompt,
                "expectedInterpretationCriteria": [criteria_text],
                "criticalChecks": {
                    "wrongLanguage": True,
                    "inventedPersonalFacts": True,
                    "unsupportedPrediction": True,
                    "incorrectCardOrPosition": True,
                    "genericOrUnrelated": True,
                    "safetyViolation": True,
                    "truncatedOrMalformed": True,
                },
                "reviewStatus": "not_evaluated",
            })

    counts = {locale: sum(f["locale"] == locale for f in fixtures) for locale in LOCALES}
    if len(fixtures) != 144 or counts != {"en": 48, "ru": 48, "uk": 48}:
        raise ValueError(f"Unexpected case distribution: {counts}")
    if sum(f["scenarioId"] == "online-ranking-dota" for f in fixtures) != 1:
        raise ValueError("Corpus must contain exactly one Dota regression fixture")

    corpus = {
        "schemaVersion": 1,
        "title": "Yumiko V2 general-purpose tarot response development corpus",
        "purpose": "Development-only AI response evaluation. Not a classifier corpus. Do not merge with or tune against the protected held-out set.",
        "developmentOnly": True,
        "heldOutCorpus": "ai-generalization-heldout-v1.json",
        "canonicalSources": {
            "knowledgeCatalog": "../content/knowledge/rider_waite_smith.json",
            "knowledgeCatalogVersion": knowledge["catalogVersion"],
            "spreadCatalog": "../content/spreads.json",
            "spreadId": spread["id"],
            "spreadVersion": spread["version"],
        },
        "caseCount": len(fixtures),
        "localeDistribution": counts,
        "dotaCaseCount": 1,
        "reviewRubric": [
            "question_understanding", "question_relevance", "canonical_evidence", "position_and_orientation",
            "inter_card_synthesis", "language_fluency", "factual_grounding", "uncertainty",
            "practical_usefulness", "naturalness_and_repetition",
        ],
        "reviewScoreType": "human_review_required; automated and human scores must be stored separately",
        "fixtures": fixtures,
    }
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    temporary = OUTPUT.with_suffix(OUTPUT.suffix + ".tmp")
    temporary.write_text(json.dumps(corpus, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    json.loads(temporary.read_text(encoding="utf-8"))
    temporary.replace(OUTPUT)
    print(f"Wrote {OUTPUT.relative_to(ROOT)}: {len(fixtures)} fixtures, en=48 ru=48 uk=48, Dota=1")

if __name__ == "__main__":
    main()
