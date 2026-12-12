//! Play as the story's cast: the player wears a character's look on their own body, so moves,
//! phone and cutscenes stay the lead's (`start_appearance_swap`), or takes the character's whole
//! body (the model change behind Become Skin and the permanent skin override).
//!
//! Nothing new is done to the game here: this file chooses, remembers and re-applies. [`drive`]
//! compares what is wanted with what the player is and makes one step towards it at a time,
//! because both changes finish some ticks after they are asked for.
//!
//! The names, model hashes and costume look numbers are facts about build 1.0.2.1, as listed by
//! the m0 mod menu's story roster (GPL-3.0; read for the facts only, no code taken).

use super::extras::{self, Extra, Kind};
use super::*;

pub(super) const FIRST: u16 = 190;

const WHOLE: u16 = 5;
const KEEP: u16 = 6;

/// The leads' models, for when the address table does not name them.
const LEADS: [u64; 2] = [0x6B13B6B43F959856, 0xFBF1DAE41545B75D];

/// One group of the cast: the names a `Pick` row shows and, beside each, the model and which of
/// the model's looks to wear (not 0 only for costumes, which are one look of an ordinary model).
macro_rules! cast {
    ($names:ident, $models:ident: $(($name:literal, $model:literal, $look:literal))*) => {
        const $names: &[&str] = &[$($name),*];
        const $models: &[(u64, u32)] = &[$(($model, $look)),*];
    };
}

cast!(MAIN, MAIN_MODELS:
    ("Lucia", 0x6B13B6B43F959856, 0) ("Jason", 0xFBF1DAE41545B75D, 0) ("Vicki", 0x63073D1EE4A0783A, 0)
    ("Mandy", 0x95460BFDB3907738, 0) ("Bae-Luxe", 0x83B2F7D66155D398, 0) ("Roxy", 0x607D06DA3E308A2C, 0)
    ("Cal", 0x78B26FDE46360CD8, 0) ("Boobie Ike", 0x1AC332332A7E7C3F, 0) ("Dre'Quan", 0x7BECE0542858499B, 0)
    ("Raul", 0x0520920FDF951443, 0) ("Brian Heder", 0xB6912A80ED6C91A8, 0)
);
cast!(WOMEN, WOMEN_MODELS:
    ("Alicia", 0x04531AD4B3DB3B07, 0) ("Andrea", 0xE9648A99E2870F62, 0) ("Annabelle", 0x0870A89DFBAA8DE1, 0)
    ("Bianca", 0xE80FCCC0D913FF5F, 0) ("Briana", 0x6A5A1E6A82D9B48C, 0) ("Cal Sister", 0x6D38AC5FA336CDDA, 0)
    ("Camila Fuentes", 0xEBC26226A6AC6C9E, 0) ("Cecilia", 0x2FE64DEA52DC13EB, 0) ("Celine", 0xD8731427EBEAE732, 0)
    ("Cellerica Cassie", 0x5E8E3F07B8965F5A, 0) ("Cellerica Jenna", 0x7F842B0070D1575E, 0)
    ("Cellerica Lauren", 0x1A27D83833E23B98, 0) ("Cellerica Megan", 0x852E7064E03C2D7F, 0)
    ("Cellerica Natalie", 0xD0BD2689FB60CC6E, 0) ("Cerise", 0x7D475B7131A025B2, 0) ("Darianna", 0xDB5B5948A15DECEA, 0)
    ("Debora", 0xE0DC02F70672B1B0, 0) ("Emelda", 0x76EA8FAE9274D7CB, 0) ("Erin Henshaw", 0x84484AADB4CD7370, 0)
    ("Evelyn", 0x0F449C920C32C876, 0) ("Farmer Wendy", 0x43192BCCFBD93D93, 0) ("Hammerlady", 0x709EA845FC7B481C, 0)
    ("Hotelwoman", 0xCA39E7145C2EC584, 0) ("Iris", 0x2B08683B167608FB, 0) ("Isabella", 0x5759723834DB9660, 0)
    ("Jacki", 0x40E0E49A387FCABB, 0) ("Jada Watts", 0xFFC7A298FA5E0088, 0) ("Janet", 0x13D35083C674335A, 0)
    ("Janice", 0x925D0FE954ABF111, 0) ("Jaylah", 0x4B7141805EFB05E7, 0) ("Kat", 0xC109B0FCFA934AE2, 0)
    ("Lexy", 0xEF81C48F4BD40ADD, 0) ("Linda", 0xDA3D607F0CD55424, 0) ("Liz Jackson", 0x4CB45E275795D02A, 0)
    ("Lorena", 0xFA190CF18324A6F2, 0) ("Lori", 0x02DF496E0482EB58, 0) ("Mam", 0xD7138B58D997BDB9, 0)
    ("Marissa Tercio", 0x74501E287A8C33DA, 0) ("Marta", 0x55D97BB83A6A9710, 0)
    ("Maryam Ansari", 0x16B8C33402F3DDC5, 0) ("Mia", 0xAC322D97811B1901, 0) ("Missy", 0xED6158D43A843656, 0)
    ("Mommy", 0x3E7B2BD347F8EBC5, 0) ("Monalisa", 0x79E5A5477516F1E9, 0) ("Nancy", 0x833A37C28AF1C140, 0)
    ("Nicole", 0x2D01873C887F0976, 0) ("Petra", 0x068490B0DFF2CD9C, 0) ("Pricilla", 0x60C2ED33168CA0AB, 0)
    ("Raina", 0x95FDE9269319160E, 0) ("Rhonda", 0x8E62D2355B0825DD, 0) ("Rita", 0x86A6F8559532C11B, 0)
    ("Rosella Gallo", 0x8845AC59A56697FA, 0) ("Selina", 0x138D0FAD85DE3DE1, 0) ("Shanese", 0xE4D48E328CA57B92, 0)
    ("Shirley Baker", 0xF46EB42F183DD48B, 0) ("Stefanie", 0x8B25FB11BCA90835, 0)
    ("Swamp Witch", 0x5CD55589D7427C79, 0) ("Valentina", 0x93C2CF3838498DD7, 0) ("Vanessa", 0xA1CB1F3B634536DA, 0)
    ("Yolanda", 0x10998CCAD8ECAA4C, 0) ("Yvonne", 0xC4EA666D0ED24750, 0) ("Zaria", 0x8382622E13384057, 0)
);
cast!(MEN, MEN_MODELS:
    ("Abe", 0x7D5C1964D94F2D9D, 0) ("Abel", 0xF9B2513AFA3DB54C, 0) ("Alvan West", 0xD37303220D88BA9F, 0)
    ("Andre", 0x741252EF75311613, 0) ("Andrés", 0x8A7A70E96C6F56A8, 0) ("Andrew", 0x17660B207FCE35BA, 0)
    ("Andrew Node", 0x479C8A2EACCFEA5B, 0) ("Andy", 0xF2E14BD4FCEBB54F, 0) ("Arnold Rubio", 0xFF74081FCEC5D72F, 0)
    ("Artim", 0x3E0FB17676E56192, 0) ("Beau", 0x4CBCEFED00B8E852, 0) ("Benicio", 0x9A81FC5197334865, 0)
    ("Bert", 0x2B7C732FAAC1D224, 0) ("Big Mike", 0x0FEB4E18559AAB0E, 0) ("Billy", 0xD6883F2119D3CF93, 0)
    ("Bledar", 0x40BE76D2B3922BDB, 0) ("Bret Vogel", 0xDA412F9F920173BC, 0) ("Brian Bradley", 0x9E6EA7CB5629A1D7, 0)
    ("Buck Wilder", 0x665AA07977360262, 0) ("Bud", 0xA742D56542B22AEA, 0) ("Buddy Krever", 0xB2883D6FED9568B5, 0)
    ("Burim", 0x1F43AFCF42AF58B2, 0) ("Cal Brother In Law", 0x9C18AC3738B41760, 0) ("Carter", 0xC1719ACF71254022, 0)
    ("César", 0xE5871D63E02803C6, 0) ("Chester", 0x0273B6861BEE4F7B, 0) ("Chester #2", 0x979140B54D3C357B, 0)
    ("Chuck", 0xBE3DFBE5E49A3B8D, 0) ("Cullen", 0xC2102A73EA3491B8, 0) ("Danny", 0x7FC4F554EAF56172, 0)
    ("Dante Fresh", 0xFF4643A0DDD8FA46, 0) ("Dardan", 0xF86525C8B70A3672, 0) ("Dave", 0xDA51D9D76A9C8CB1, 0)
    ("Dealergoon Joe", 0x16EF8D8FBB7F364E, 0) ("Dealergoon Milton", 0x9F1EA99D70037EDB, 0)
    ("Dobbs", 0x92279AD0CDCF18F0, 0) ("Dodo Steve", 0x2B0C04BE04A78598, 0)
    ("Donatello Lambrini", 0x9FC8A0398122A316, 0) ("Donnie", 0x83F67AB793458094, 0) ("Doug", 0xE9DE170957DE53D4, 0)
    ("Dr Ray Dangelo", 0x8D3C013202AE605D, 0) ("Dr. Bill", 0x89A8C70FDD1586B4, 0) ("Dylan Mac", 0x07F303F56853E280, 0)
    ("Elonzo", 0x4FE4325A8E0EE0A4, 0) ("Emilio", 0xD1BDD587D901B9C0, 0) ("Enrique Romero", 0x56788E205EFA6C5B, 0)
    ("Erjon", 0x8D5DAF70F32CAC46, 0) ("Ernesto", 0xA7832C67CBFB22DE, 0) ("Fabien Larouche", 0x8AF7967D74B6EC24, 0)
    ("Farmer Ronny", 0xC0E7588F4EBEC5F4, 0) ("Felipe", 0xB530F1D8BEA1BB96, 0) ("Felixtheten", 0x21E1B093672CB59C, 0)
    ("Florencio", 0x74DC65CFC258BE43, 0) ("Floyd", 0x0FD35875F1E1407E, 0) ("Francisco", 0xA09A5736ADFBF1CC, 0)
    ("Frank", 0xE4C1BF3F1BC25AB6, 0) ("Freddie", 0x3C19DC56336CA738, 0) ("Gabriel", 0x078CC8019E6F59CC, 0)
    ("Gil Reynolds", 0xFA11175EA847539D, 0) ("Giorgio", 0xFC9A08357559795F, 0) ("Gustavo", 0x89A812A4B73AF802, 0)
    ("Halifax", 0xEA6FAF33F6C82D0C, 0) ("Hank", 0x9011E026190E714D, 0) ("Hector Bookie", 0x7993F6D07473025A, 0)
    ("Herbert Watson", 0xC5D1FA60FF5A277F, 0) ("Jackson Strap", 0x2E4F667A9D1B7DFA, 0)
    ("Jalen", 0xFCF77EDD716046EB, 0) ("Jasir", 0xC8AD120985B78ED9, 0) ("Jeff", 0x8D8EAD865B4F77AD, 0)
    ("Jeremy", 0x01FF96CDDAA6B347, 0) ("Jeremy #2", 0x3540F0744E04D1E1, 0) ("Jerry Turner", 0x1B40CBE9B70A631B, 0)
    ("Jimmy De Santa", 0x3C8873A0ACCDAB46, 0) ("Jimmy Speargunguy", 0x35876C80FDFD1D3B, 0)
    ("Joe Lannuzzi", 0x90C2E5675897EE6A, 0) ("Joey", 0xCEB6A4F38C4B2053, 0) ("Jose Bermudez", 0x6A562FC9F3674628, 0)
    ("Judd", 0xF137511DFD7B98EB, 0) ("Justin Tipman", 0x34171362B670A572, 0) ("Kamal", 0x7FCE5ACD0EA927B3, 0)
    ("Karim", 0xF04E30C86AED4EDB, 0) ("Kenny Brewster", 0x96D3EA1D9B866484, 0) ("Kent Andrews", 0xB42A05C22F1BC892, 0)
    ("Kent Paul", 0x7836E06DB44B1C9A, 0) ("Kenton", 0xA27C3730945B0C1C, 0) ("Kevin Kueh", 0xC9AAE11315F59002, 0)
    ("Kordell", 0x0E60896E7DE02D39, 0) ("Kyle", 0xC943394E40491572, 0) ("Kyle #2", 0xF096E6B4AAD30EC3, 0)
    ("Lance The Dancer", 0x97EB860B08D7BFB4, 0) ("Lavaughn", 0x5D695AD7FA3BD255, 0) ("Levi", 0xA7424D94DA17BA53, 0)
    ("Little Sal", 0x78B204605BA13D15, 0) ("Lucia Dad", 0x62C9FB89039F1429, 0) ("Luis", 0x014AEF1483635512, 0)
    ("Maleek Rivers", 0x1624E1A96E07BB8E, 0) ("Manny", 0xF1E441649D940C24, 0) ("Manuel", 0x6FBCD3781C5FD4D0, 0)
    ("Marcel", 0x9E284887CDD94A13, 0) ("Marco", 0x0A231E3CF60FEC44, 0) ("Mario The Dancer", 0x319748DE90CE237C, 0)
    ("Marv", 0x514AC8CD0E5A255B, 0) ("Mattia", 0xE344F3E3EDE0DC42, 0) ("Merman", 0x3F6F7EC69874889A, 0)
    ("Mike Jimenez", 0x22EC86050BBF5E5D, 0) ("Moses Watkins", 0x76C91BA0F5379A32, 0)
    ("Mr. Mangrove", 0x46A101CE3B499DEC, 0) ("Naked John", 0x2A48446C69F9D5FA, 0) ("Nate", 0x51BB15FE764813B4, 0)
    ("Noah", 0xDC81117A423193D2, 0) ("Nolan Crockett", 0x08E0A12EAD79FF7F, 0) ("Omar", 0x81379303F4ECADD1, 0)
    ("Papa Audacity", 0x8F452476FE52D30E, 0) ("Percy", 0x643CBE8ADDDC9C02, 0) ("Pete", 0xB1F37F6DA0F3B21D, 0)
    ("Pete Galecki", 0xB39A608110A56C9D, 0) ("Phil Cassidy", 0xEB357E38621B8C2E, 0) ("Phil Jr", 0x862A1F6FA33996DF, 0)
    ("Rafanavarro", 0x5C23677FDAD9F94A, 0) ("Randy", 0x021677E295606662, 0) ("Raymond", 0x802A4242F58999E5, 0)
    ("Ricky", 0x416789C687BFC390, 0) ("Ricky (Billy's Gang)", 0xCCFFC6CA24EC3DE3, 0)
    ("Rob Car Salesman", 0xF21B7DB3C98F9A00, 0) ("Rocky", 0x8C3490CCB950FAAF, 0)
    ("Roman Olson", 0x5C5D85649D68D72E, 0) ("Royce", 0x0067870D24445E05, 0) ("Rudy", 0xFC8B0D7F53E843CD, 0)
    ("Santiago", 0x1210D94BBFEF7B56, 0) ("Santiago #2", 0x426320035851F59A, 0) ("Santino", 0x8F229052DC6956C0, 0)
    ("Shane", 0xF80F6F17B225274A, 0) ("Theo", 0x693D0F612E97A026, 0) ("Thiago", 0xF912FE88A463C443, 0)
    ("Todd Bancroft", 0x44B2F41FDDB4734B, 0) ("Tyler", 0xE10558767EC539C2, 0)
    ("Tyrone Havenall", 0x5CFAFD8AF4307F63, 0) ("Tyrone Russo", 0x62052CE2A2E08B1C, 0)
    ("Vinny", 0xD3993191EAB01790, 0) ("Wade", 0xFE7A811A27EA69A5, 0) ("Wesley Simmons", 0xA4C56BEC88263A0F, 0)
    ("Wyman", 0x76596606902DA9B0, 0) ("Yago", 0x62F4988DC9E3215F, 0) ("Yasmani Cabrera", 0x473B27CB891444AC, 0)
    ("Zach", 0x045AC109D9567A91, 0) ("Zeek", 0xE83F85303D56C1D2, 0)
);
cast!(OTHERS, OTHERS_MODELS:
    ("Alex", 0x82C9B1297F82B78F, 0) ("Ali", 0xE51C07D47574E857, 0) ("Anchor Bartender", 0xE7E014D482974E05, 0)
    ("Aussie", 0x78B503738907CE36, 0) ("Bailey", 0x34E708A23009DDB6, 0) ("Bailey Moore", 0xDA23469A7CD6714B, 0)
    ("Bar Aviator1", 0xDCD799A2274214C5, 0) ("Bar Aviator2", 0x5C2B66C1BC284E40, 0)
    ("Bar Aviator4", 0xCDE8DE02C10F3125, 0) ("Bar Dancer", 0x7591E3692BC9A4F6, 0) ("Beefslap", 0xA1049361F5E5884C, 0)
    ("Beelzebub", 0x9CBA6E69C5500518, 0) ("BJ", 0xE6CBA91C740FAA34, 0) ("Bones", 0x80A5A1F395CFDB51, 0)
    ("Boobie Driver", 0xF7BA14742E80440A, 0) ("Bush", 0x93953B7A07999C07, 0) ("Cameron", 0x9848B1FDD0FE7391, 0)
    ("Cass", 0x326C6B5FFBC242A2, 0) ("Castro", 0xAE4ACCBF83946854, 0) ("Catfish", 0x81D06B37B96821F6, 0)
    ("Club VIP Guest", 0x4754418711B410C1, 0) ("Construction Boss", 0x2BEBCC7A03E6177A, 0)
    ("Cordite Brown", 0x11321B7796DED18D, 0) ("Courtney", 0x300908822906A50C, 0)
    ("Courtney Maypole", 0xE4E6C1229DE1FF1F, 0) ("Cryptonut", 0x0C11C6FBA9C2772E, 0)
    ("Delights Bartender", 0x1658EFE04FFBAD08, 0) ("Delights Bouncer", 0x96D92D9F2D39D637, 0)
    ("Delights Club DJ", 0x4A7DC1C221686FA7, 0) ("Dick Pic", 0x25639BB3D981E7D1, 0)
    ("Dirtycop #1", 0xDFD6736EAE43BE37, 0) ("Dirtycop #2", 0x1BEA588ACACF75AD, 0)
    ("DJ Pretzel", 0x23A7832683914DDC, 0) ("DJ Sj Manager", 0xA35FA194C4F0EB23, 0)
    ("DJ TipDollaz", 0xBB8132D80F85861B, 0) ("Donatello Assistant", 0x1EA232F940B6CA08, 0)
    ("Dook", 0xC2BDC94330BA6E27, 0) ("Dorean", 0x3294430CA07D09DF, 0) ("Douche", 0xAEC5DB22DADB208D, 0)
    ("Dr Merle", 0xED445A06288453DE, 0) ("Dumpster", 0x0F5D064738F8C03E, 0) ("Dunk", 0x9778D5251724F0BC, 0)
    ("DWNPLY", 0xD2BE373AECA72031, 0) ("Ej Billysgang", 0xD3263019B60A28D1, 0) ("Fabi", 0x8D6042705E8ADD98, 0)
    ("Facetat", 0x3A0C8CAA6D5F5243, 0) ("Fire Marshal", 0xBB49149E2D33CDE9, 0) ("Firewitch", 0xA1E0CA1796094E61, 0)
    ("Frankie Delight", 0x0A6895FE9887E668, 0) ("Hitman", 0x1360AE277E105942, 0) ("Homeowner", 0x5EBD679A8F559A8B, 0)
    ("Hotel Bartender", 0xEE5DD294D2928521, 0) ("Jess", 0x522007F2E2D2E61D, 0) ("Jordan", 0x3476B4C63CCBBCFD, 0)
    ("Kai", 0xD52B14AB471F5EB6, 0) ("Kd", 0x73DAF6954737F08F, 0) ("Liquid Wilson", 0xEFCFD42B948E15C3, 0)
    ("Lucky The Dancer", 0x67BDB9CC6A2F38BD, 0) ("Mangrove Hunter", 0xCC12CB6F1BF64EE7, 0)
    ("Méndez", 0x05E34E142A69AB81, 0) ("Out Of Towner", 0x312801A48B34C518, 0)
    ("Parole Officer", 0xCE2C08B13D84309F, 0) ("Party Exassist", 0x6E4EEF2F33F41EEB, 0)
    ("Pisswasser Nein", 0x932F1943F1AF2247, 0) ("Pooch", 0xDC05A04BC981F1F5, 0) ("Pool Shark", 0x229FC8CADF672D36, 0)
    ("President Russo", 0xEAC9AC776ADC479A, 0) ("Rosebud", 0x0C84ABA1DA98953E, 0)
    ("RunThaGauntlet", 0x584EAEA2D799D824, 0) ("Sam (Billy's Gang)", 0x5D040BC4A4CFCE56, 0)
    ("Sam the Bookie", 0x6B9599B1BFD25C45, 0) ("Sandy", 0x3746F6D0A9F151E2, 0) ("Savon", 0x7EAC36DEBE2A9A58, 0)
    ("Scarlet Sun", 0x30F602CD4A502DB8, 0) ("Skinny", 0x62318D82E9889B89, 0) ("Sparky", 0xCCC9F72EB8F17FBE, 0)
    ("Statewide Attorney", 0x9D23A0D3048B6BDE, 0) ("Sweat Juicy", 0x866AF8FDD10EB866, 0)
    ("Tal Bu", 0x4C705A0AB29A91FF, 0) ("Tal DJ Bd", 0x5780ABBEB2542BD8, 0) ("Tal DJ Sj", 0x6C0884DAF00C83F0, 0)
    ("Tal Kb", 0x4B5B3483DC519808, 0) ("Tal Sk", 0xB946CB1AE368E75F, 0) ("Tal Sr", 0xB4F612524ED9E2FB, 0)
    ("Terro", 0x4568010501D960A9, 0) ("The Destroyer", 0x313134F362F52AFE, 0) ("The Hitman", 0x47552309E06E00EB, 0)
    ("The President", 0x8A44009E1F112BE0, 0) ("Theimmigrator", 0x68EB4CBE3033B00F, 0)
    ("Tub Drummer", 0x5D4CC92CFF530693, 0) ("Viper", 0x18CFE8DEEB846F47, 0) ("Vypertec", 0xA3747638CB2DB98B, 0)
    ("Watchdealer", 0xE06F4C6C886BAA9C, 0) ("Wax", 0x91C022B6A00AAF95, 0) ("Y Valet Svr", 0x45786D24EDAB10D3, 0)
);
cast!(COSTUMES, COSTUMES_MODELS:
    ("Lioness Fursuit", 0xC10B46C5B409C8E8, 3) ("Fox Fursuit", 0xC10B46C5B409C8E8, 2)
    ("Furry Hoodie And Paws", 0xC10B46C5B409C8E8, 1) ("Gorilla Suit", 0x2155EDE2CF668998, 5)
    ("Swamp Monster Suit", 0xA49B6FA4011A1447, 3)
);

const GROUPS: [&[(u64, u32)]; 5] = [MAIN_MODELS, WOMEN_MODELS, MEN_MODELS, OTHERS_MODELS, COSTUMES_MODELS];

pub(super) const ROWS: &[Extra] = &[
    /* 0 */ Extra { label: "Play As: Main Cast", desc: "Turns you into a lead or one of their closest friends. Left and right choose.", kind: Kind::Pick(MAIN) },
    /* 1 */ Extra { label: "Play As: Women", desc: "Turns you into one of the story's women. Left and right choose.", kind: Kind::Pick(WOMEN) },
    /* 2 */ Extra { label: "Play As: Men", desc: "Turns you into one of the story's men. Left and right choose.", kind: Kind::Pick(MEN) },
    /* 3 */ Extra { label: "Play As: Others", desc: "Turns you into one of the story's other characters. Left and right choose.", kind: Kind::Pick(OTHERS) },
    /* 4 */ Extra { label: "Play As: Costumes", desc: "Puts you in a full costume from the story. Left and right choose.", kind: Kind::Pick(COSTUMES) },
    /* 5 */ Extra { label: "Whole Body", desc: "Takes the character's own body too, not only their look. Costumes are always worn.", kind: Kind::Toggle },
    /* 6 */ Extra { label: "Keep This Character", desc: "Keeps who you play as through loading, cutscenes and the next start of the game.", kind: Kind::Toggle },
    /* 7 */ Extra { label: "Back To Yourself", desc: "Gives you your own body and look back.", kind: Kind::Action },
];

#[derive(Clone, Copy, PartialEq, Debug)]
struct Want {
    model: u64,
    look: u32,
    /// Take the model itself, not its look on the player's own model.
    whole: bool,
}

struct Cast {
    want: Option<Want>,
    /// The look last asked for with `start_appearance_swap`: model and look number.
    worn: Option<(u64, u32)>,
    /// Steps left to try before giving up on `want` (a model that will not load, say).
    todo: u8,
    /// Rounds of [`drive`] to let pass first, after a start that found a kept character.
    wait: u8,
    loaded: bool,
}
static CAST: Mutex<Cast> = Mutex::new(Cast { want: None, worn: None, todo: 0, wait: 0, loaded: false });

const TRIES: u8 = 5;

fn file() -> std::path::PathBuf {
    crate::config::resolve_stuff_dir().join("cast.txt")
}

fn to_line(w: Want) -> String {
    format!("{:016X} {} {}", w.model, w.look, u8::from(w.whole))
}

fn from_line(line: &str) -> Option<Want> {
    let mut it = line.split_whitespace();
    let model = u64::from_str_radix(it.next()?, 16).ok().filter(|m| *m != 0)?;
    let look = it.next()?.parse().ok()?;
    Some(Want { model, look, whole: it.next()? == "1" })
}

/// The kept character is one line in `x3viceStuff\cast.txt`; no file, nothing kept.
fn save(c: &Cast) {
    match c.want.filter(|_| extras::is_on(FIRST + KEEP)) {
        Some(w) => drop(std::fs::write(file(), to_line(w))),
        None => drop(std::fs::remove_file(file())),
    }
}

fn is_lead(rvas: &RvaTable, model: u64) -> bool {
    LEADS.contains(&model) || [rvas.protag_model_hash_0, rvas.protag_model_hash_1].iter().any(|h| *h != 0 && *h == model)
}

/// One step from what the player is towards `want`, or nothing when they are already there or a
/// change is still on its way.
fn drive(base: u64, rvas: &RvaTable, c: &mut Cast) {
    let Some(w) = c.want else { return };
    if HAS_PENDING_PED.load(Ordering::Relaxed) || HAS_PENDING_APPEARANCE.load(Ordering::Relaxed) {
        return;
    }
    let Some(now) = read_local_ped(base, rvas).and_then(read_ped_model_hash64) else { return };
    if c.wait > 0 {
        c.wait -= 1;
        return;
    }
    let keep = extras::is_on(FIRST + KEEP);
    let armed = APPEARANCE_SWAP_ARMED.load(Ordering::Acquire);
    let pinned = PERM_SKIN_ACTIVE.load(Ordering::Acquire) && PERM_SKIN_OVERRIDE_HASH64.load(Ordering::Acquire) == w.model;
    let there = if w.whole {
        now == w.model && (pinned || !keep)
    } else {
        is_lead(rvas, now) && armed && c.worn == Some((w.model, w.look)) && APPEARANCE_DONOR_HASH64.load(Ordering::Relaxed) == w.model
    };
    if there {
        // Kept: a load or a death undoes it and it is put back. Not kept: done with it.
        c.todo = if keep { TRIES } else { 0 };
        return;
    }
    if c.todo == 0 {
        return;
    }
    c.todo -= 1;
    if w.whole {
        if armed {
            revert_appearance_swap(base, rvas);
            c.worn = None;
        }
        if keep {
            apply_set_permanent_skin(base, rvas, true, w.model, true);
        } else {
            capture_original_player_skin_once(base, rvas);
            start_ped_spawn_full(base, rvas, w.model, 5, 0, false, false, None, None);
        }
    } else if !is_lead(rvas, now) {
        // A look is worn on the lead's own body: back to it first.
        apply_clear_permanent_skin_and_restore(base, rvas);
    } else {
        if PERM_SKIN_ACTIVE.load(Ordering::Acquire) {
            apply_set_permanent_skin(base, rvas, false, 0, false);
        }
        start_appearance_swap(base, rvas, w.model, w.look);
        c.worn = Some((w.model, w.look));
    }
}

fn back(base: u64, rvas: &RvaTable, c: &mut Cast) {
    (c.want, c.worn, c.todo) = (None, None, 0);
    if APPEARANCE_SWAP_ARMED.load(Ordering::Acquire) || HAS_PENDING_APPEARANCE.load(Ordering::Relaxed) {
        revert_appearance_swap(base, rvas);
    }
    let Some(now) = read_local_ped(base, rvas).and_then(read_ped_model_hash64) else { return };
    if !is_lead(rvas, now) {
        apply_clear_permanent_skin_and_restore(base, rvas);
    } else if PERM_SKIN_ACTIVE.load(Ordering::Acquire) {
        apply_set_permanent_skin(base, rvas, false, 0, false);
    }
}

pub(super) fn apply(base: u64, rvas: &RvaTable, row: u16, on: bool) {
    let Ok(mut c) = CAST.try_lock() else { return };
    match row {
        0..=4 => {
            let Some(&(model, look)) = extras::picked(FIRST + row).and_then(|(n, _)| GROUPS[usize::from(row)].get(n)) else {
                return;
            };
            c.want = Some(Want { model, look, whole: look == 0 && extras::is_on(FIRST + WHOLE) });
            (c.todo, c.wait) = (TRIES, 0);
        }
        WHOLE => {
            if let Some(w) = &mut c.want {
                w.whole = on && w.look == 0;
                c.todo = TRIES;
            }
        }
        KEEP => {
            c.todo = TRIES;
            // Off: the body stays, but nothing puts it back any more.
            if !on && c.want.is_some_and(|w| w.whole) {
                apply_set_permanent_skin(base, rvas, false, 0, false);
            }
        }
        _ => back(base, rvas, &mut c),
    }
    save(&c);
    drive(base, rvas, &mut c);
}

pub(super) fn tick(base: u64, rvas: &RvaTable, tick: u64) {
    if tick % 30 != 0 {
        return;
    }
    let Ok(mut c) = CAST.try_lock() else { return };
    if !c.loaded {
        c.loaded = true;
        if let Some(w) = std::fs::read_to_string(file()).ok().and_then(|s| from_line(&s)) {
            extras::set_on(FIRST + KEEP, true);
            extras::set_on(FIRST + WHOLE, w.whole);
            // 20 rounds with the player there: the world is up before anything is changed.
            (c.want, c.todo, c.wait) = (Some(w), TRIES, 20);
        }
    }
    drive(base, rvas, &mut c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_line_round_trips() {
        let w = Want { model: 0x6307_3D1E_E4A0_783A, look: 3, whole: true };
        assert_eq!(from_line(&to_line(w)), Some(w));
        assert_eq!(from_line(""), None);
        assert_eq!(from_line("0 0 0"), None);
    }
}
