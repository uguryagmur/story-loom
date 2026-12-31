use loom_core::Language::{EnglishUk, EnglishUs};
use loom_spell::Speller;

const RIGHT: &str = "
a I the and house houses house's houses' run running ran runner child children children's mouse mice
believe believed believing receive necessary necessarily accommodate separate definitely occurred occurrence
beginning until weird their there they're friend friendship government environment library February Wednesday
don't can't won't isn't aren't wasn't couldn't shouldn't I'm I've I'll I'd you're you've he's she'd we'll
don’t can’t it’s that’s who's let's o'clock ma'am y'all d'you
'tis 'twas 'em 'til goin' nothin' o' an' ol'
London London's Paris Boston Mary Mary's Mary'll Tom'd Elizabeth Zeynep Zeynep's Ahmet Istanbul McDonald McDonald's
HOUSE LONDON THE NASA NASA's UK XVIII iPhone
café cafe naïve naive fiancée résumé cliché façade
well-known half-past mother-in-law re-enter co-operate wh-what ex-husband twenty-one
oh ah ugh hmm shh psst huh wow ouch oops yeah nah yep nope okay OK noooo Sooo aaah
gonna gotta wanna kinda dunno gotten afterwards judgment judgement
whisper whispered whispering murmured sighed shrugged glanced frowned chuckled muttered
heartbroken moonlight candlelight windowsill doorstep footsteps eyelashes cobblestones
beautiful beautifully quietly suddenly happily angrily gracefully reluctantly
write wrote written writing thought through though thorough enough cough bough
knight knife knee gnome psychology pneumonia rhythm rhyme queue colonel lieutenant
unhappy unbelievable irresponsible misunderstanding overwhelming indistinguishable internationalization";

const WRONG: &str = "
recieve beleive definately seperate untill wierd occured occurence accomodate neccessary goverment enviroment
publically arguement begining buisness cemetary collegue comming concious dissapoint embarass existance foriegn
freind gaurd grammer happend harrass independant interupt knowlege liason millenium noticable paralel persistant
posession prefered priviledge recomend refered religous relevent rythm sieze sucess supercede suprise tommorow
truely tyrany unforseen usefull vaccum visable writting yeild thier becuase wich whith hte adn nto teh alot
firey miniscule calender dosen't dont't houze runing beautifull suddenlly wisper murmered shruged
london paris elizabeth mary's THe hOuse Lodnon well-knwon
havent wouldnt tounge greatful adress asdfgh";

fn wrong(speller: &Speller, words: &str) -> Vec<String> {
    words
        .split_whitespace()
        .filter(|w| !speller.misspelled(w, &|_| false).is_empty())
        .map(String::from)
        .collect()
}

#[test]
fn right_words() {
    assert!(RIGHT.split_whitespace().count() >= 150);
    for lang in [EnglishUs, EnglishUk] {
        assert_eq!(wrong(&Speller::new(lang), RIGHT), [""; 0], "{lang:?}");
    }
}

#[test]
fn wrong_words() {
    let all: Vec<&str> = WRONG.split_whitespace().collect();
    assert!(all.len() >= 80);
    for lang in [EnglishUs, EnglishUk] {
        assert_eq!(wrong(&Speller::new(lang), WRONG), all, "{lang:?}");
    }
}

#[test]
fn accents_and_hyphens_of_speech() {
    let speller = Speller::new(EnglishUs);
    // Accents apart from their letters, as macOS writes them, and those few people type.
    let accents =
        "cafe\u{301} voila\u{300} fe\u{302}te pin\u{303}ata nai\u{308}ve jalapeño rôle façade coöperate";
    assert_eq!(wrong(&speller, accents), [""; 0]);
    assert_eq!(wrong(&speller, "cafe\u{301}s jalapeñño"), ["jalapeñño"]);
    // Somebody speaks slowly: the parts are no words, but the whole is one.
    assert_eq!(wrong(&speller, "won-der-ful nev-er"), [""; 0]);
    assert_eq!(wrong(&speller, "won-dre-ful"), ["won-dre-ful"]);
}

#[test]
fn american_and_british() {
    let american = "color center traveling theater gray honor";
    let british = "colour centre travelling theatre honour";
    let [us, uk] = [EnglishUs, EnglishUk].map(Speller::new);
    assert_eq!(wrong(&us, american), [""; 0]);
    assert_eq!(wrong(&uk, british), [""; 0]);
    assert_eq!(wrong(&us, "colour centre travelling honour"), ["colour", "centre", "travelling", "honour"]);
    assert_eq!(wrong(&uk, "color center traveling honor"), ["color", "center", "traveling", "honor"]);
    assert_eq!(wrong(&uk, "organise organize realised realized"), [""; 0]);
    assert_eq!(us.suggest("colour", 3)[0], "color");
    assert_eq!(uk.suggest("color", 3)[0], "colour");
}

#[test]
fn known_words() {
    let speller = Speller::new(EnglishUs);
    let known = |w: &str| w.eq_ignore_ascii_case("zorvan");
    let text = "“Zorvan's here,” said ZORVAN. Zorvan’d know. Zorvans! 'Zorvan'";
    let found: Vec<&str> = speller.misspelled(text, &known).into_iter().map(|r| &text[r]).collect();
    assert_eq!(found, ["Zorvans"]);
    let text = "Zorvan's sword";
    let found: Vec<&str> = speller.misspelled(text, &|_| false).into_iter().map(|r| &text[r]).collect();
    assert_eq!(found, ["Zorvan"]);
}

#[test]
fn suggestions() {
    let speller = Speller::new(EnglishUs);
    for (wrong, right) in [
        ("recieve", "receive"),
        ("definately", "definitely"),
        ("teh", "the"),
        ("Teh", "The"),
        ("seperate", "separate"),
        ("wierd", "weird"),
        ("WIERD", "WEIRD"),
        ("occured", "occurred"),
        ("dont", "don't"),
        ("freind", "friend"),
        ("becuase", "because"),
        ("london", "London"),
        ("tommorow", "tomorrow"),
        ("untill", "until"),
        ("begining", "beginning"),
    ] {
        let list = speller.suggest(wrong, 5);
        assert_eq!(list.first().map(String::as_str), Some(right), "{wrong}: {list:?}");
    }
    assert!(speller.suggest("alot", 8).contains(&"a lot".to_string()));
    assert_eq!(speller.suggest("xqzvkjw", 5), [""; 0]);
}
