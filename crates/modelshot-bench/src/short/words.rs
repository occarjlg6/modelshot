//! The words that stand around an answer in the six languages of the program,
//! in small letters.
use std::{collections::HashSet, sync::OnceLock};

/// Words and phrases with a comma between them.
pub(super) struct List {
    text: &'static str,
    all: OnceLock<HashSet<&'static str>>,
}

impl List {
    const fn new(text: &'static str) -> Self {
        Self {
            text,
            all: OnceLock::new(),
        }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &'static str> {
        self.text.split(", ")
    }

    pub(super) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(super) fn has(&self, word: &str) -> bool {
        let all = self.all.get_or_init(|| self.iter().collect());
        all.contains(word)
    }

    /// What follows a word or a phrase of the list at the start of a text.
    pub(super) fn after<'a>(&self, text: &'a str) -> Option<&'a str> {
        self.iter().find_map(|word| {
            let rest = text.strip_prefix(word)?;
            (!rest.starts_with(char::is_alphanumeric)).then_some(rest)
        })
    }
}

/// The words that announce an answer in one language.
pub(super) struct Words {
    /// What can stand before the noun, as in "Final answer: 42".
    pub before: List,
    pub nouns: List,
    /// Nouns that announce one only as in "the correct option is B" and "the
    /// final result is 42", or in the first and the last line. Any other result
    /// can be a step on the way.
    pub others: List,
    /// What can stand after it, as in "La respuesta final es 42".
    pub after: List,
    /// With the English one, because a question in another language can ask for
    /// a line in English. Models then write "La respuesta is: 42", too.
    pub verbs: List,
    /// What can stand between the verb and the answer, as in "The answer is
    /// therefore 42".
    pub links: List,
    /// What makes "Here is the answer: 42" an answer, while "Check the
    /// answer: 6 × 7" is none.
    pub leads: List,
    /// What stands before the verb and the noun, as in "Daher ist die Antwort
    /// 42".
    pub turned: List,
    /// What begins a condition, as in "If you count both days, the answer is
    /// 43".
    pub ifs: List,
}

pub(super) static LANGUAGES: [Words; 6] = [
    Words {
        before: List::new(
            "the, my, final, correct, right, best, short, corrected, revised, \
             updated, new, actual, real, true, exact, quick, direct, simple, \
             full, complete, overall, only",
        ),
        nouns: List::new("answer, answers, ans"),
        others: List::new(
            "option, choice, result, solution, total, sum, count, number, \
             value, order, output",
        ),
        after: List::new("to, the, this, question, should, would, must"),
        verbs: List::new("is, are, be"),
        links: List::new(
            "therefore, thus, hence, then, so, indeed, simply, actually, \
             really, clearly, obviously, definitely, certainly, probably, \
             likely, just, still, now, again, exactly, precisely, finally, of \
             course, in fact, in short, in this case, as expected, as a \
             result, after all, consequently, accordingly",
        ),
        leads: List::new("here, is, s, this, so, thus, therefore, hence"),
        turned: List::new(""),
        ifs: List::new("if, unless"),
    },
    Words {
        before: List::new("la, las, el, mi, mejor, nueva, verdadera, única"),
        nouns: List::new("respuesta, respuestas"),
        others: List::new(
            "opción, alternativa, resultado, solución, total, suma, número, \
             valor, orden, salida",
        ),
        after: List::new(
            "a, la, pregunta, final, finales, correcta, correctas, correcto, \
             corta, definitiva, corregida, revisada, actualizada, exacta, \
             rápida, directa, simple, completa, breve, debe, debería",
        ),
        verbs: List::new("es, son, ser, sería, is"),
        links: List::new(
            "por lo tanto, por tanto, entonces, así, pues, simplemente, \
             claramente, exactamente, precisamente, realmente, probablemente, \
             definitivamente, finalmente, en realidad, en efecto, sin duda, \
             por supuesto, por consiguiente, en consecuencia",
        ),
        leads: List::new("aquí, está, tienes, esta, es, entonces, tanto"),
        turned: List::new(""),
        ifs: List::new("si"),
    },
    Words {
        before: List::new(
            "la, les, le, ma, bonne, bonnes, bon, meilleure, nouvelle, vraie, \
             seule",
        ),
        nouns: List::new("réponse, réponses"),
        others: List::new(
            "option, choix, résultat, solution, total, somme, nombre, valeur, \
             ordre, sortie",
        ),
        after: List::new(
            "à, la, question, final, finale, finales, correct, correcte, \
             correctes, courte, définitive, corrigée, révisée, exacte, rapide, \
             directe, simple, complète, brève, doit, devrait",
        ),
        verbs: List::new("est, sont, être, serait, is"),
        links: List::new(
            "donc, ainsi, alors, simplement, clairement, exactement, \
             précisément, réellement, probablement, finalement, bien, par \
             conséquent, en conséquence, en effet, en fait, bien sûr, sans \
             doute",
        ),
        leads: List::new("voici, c, est, donc"),
        turned: List::new(""),
        ifs: List::new("si"),
    },
    Words {
        before: List::new(
            "die, das, meine, finale, endgültige, richtige, korrekte, beste, \
             kurze, korrigierte, überarbeitete, aktualisierte, neue, \
             tatsächliche, genaue, exakte, schnelle, direkte, einfache, \
             vollständige, einzige",
        ),
        nouns: List::new("antwort, antworten, endantwort, endergebnis"),
        others: List::new(
            "option, ergebnis, lösung, summe, zahl, wert, gesamtzahl, \
             reihenfolge, ausgabe",
        ),
        after: List::new("auf, die, frage"),
        verbs: List::new("ist, sind, lautet, lauten, wäre, is"),
        links: List::new(
            "also, daher, somit, folglich, demnach, damit, dann, deshalb, \
             einfach, genau, tatsächlich, wirklich, eindeutig, natürlich, \
             wahrscheinlich, nun, schließlich, infolgedessen, in der tat, ohne \
             zweifel",
        ),
        leads: List::new("hier, ist, das, also"),
        turned: List::new(
            "also, daher, somit, folglich, demnach, damit, dann, deshalb, so, \
             nun, schließlich, letztlich, insgesamt, entsprechend, \
             dementsprechend",
        ),
        ifs: List::new("wenn, falls"),
    },
    Words {
        before: List::new("a, as, o, minha, melhor, nova, verdadeira, única"),
        nouns: List::new("resposta, respostas, gabarito"),
        others: List::new(
            "opção, alternativa, resultado, solução, total, soma, número, \
             valor, ordem, saída",
        ),
        after: List::new(
            "à, a, para, pergunta, final, finais, correta, corretas, correto, \
             certa, certo, curta, definitiva, definitivo, corrigida, \
             corrigido, revisada, revisado, atualizada, atualizado, exata, \
             rápida, direta, simples, completa, breve, deve, deveria",
        ),
        verbs: List::new("é, são, ser, seria, is"),
        links: List::new(
            "portanto, então, assim, logo, simplesmente, claramente, \
             exatamente, precisamente, realmente, provavelmente, finalmente, \
             por isso, por conseguinte, consequentemente, na verdade, de fato, \
             sem dúvida",
        ),
        leads: List::new("aqui, está, esta, é, então, portanto"),
        turned: List::new(""),
        ifs: List::new("se"),
    },
    Words {
        before: List::new("la, le, il, mia, migliore, nuova, vera, unica"),
        nouns: List::new("risposta, risposte"),
        others: List::new(
            "opzione, alternativa, risultato, soluzione, totale, somma, \
             numero, valore, ordine, output",
        ),
        after: List::new(
            "alla, domanda, finale, finali, corretta, corrette, corretto, \
             giusta, breve, definitiva, rivista, aggiornata, esatta, rapida, \
             diretta, semplice, completa, deve, dovrebbe",
        ),
        verbs: List::new("è, sono, essere, sarebbe, is"),
        links: List::new(
            "quindi, dunque, perciò, pertanto, allora, semplicemente, \
             chiaramente, esattamente, precisamente, realmente, probabilmente, \
             finalmente, proprio, infatti, di conseguenza, in effetti, in \
             realtà, senza dubbio",
        ),
        leads: List::new("ecco, questa, è, quindi"),
        turned: List::new(""),
        ifs: List::new("se"),
    },
];

/// What makes an option or a result the answer.
pub(super) static QUALITIES: List = List::new(
    "final, finale, finales, correct, right, best, correcta, correcto, mejor, \
     bonne, bon, correcte, meilleure, richtige, korrekte, beste, endgültige, \
     correta, correto, certa, melhor, corretta, corretto, giusta, migliore",
);

/// What can stand between a denial and what it denies, as in "I do not think
/// that the answer is" and "The answer cannot be".
pub(super) static BETWEEN: List = List::new(
    "can, could, may, might, will, possibly, think, believe, true, that, \
     puede, podría, creo, cierto, verdad, que, peut, pourrait, pense, crois, \
     vrai, pode, poderia, acho, verdade, può, potrebbe, credo, vero, che",
);

/// What makes "A common wrong answer is 43" no answer of the reply.
pub(super) static WRONG: List = List::new(
    "wrong, incorrect, naive, intuitive, ingenua, intuitiva, mauvaise, fausse, \
     naïve, falsche, ingênua",
);

/// The answers of the title "Why other answers are wrong".
pub(super) static PLURALS: List =
    List::new("answers, respuestas, réponses, antworten, respostas, risposte");

/// What makes them the answers of somebody else.
pub(super) static ELSE: List = List::new("other, otras, autres, andere, anderen, outras, altre");

/// What names an answer that the reply does not give, as in "You might think
/// the answer is 42" and "People often conclude incorrectly that it is 42".
pub(super) static GUESSES: List = List::new(
    "people say, people think, some say, some think, many say, many think, \
     might think, may think, could think, might say, may say, would think, \
     would say, would expect, might expect, might guess, might assume, \
     tempting, at first glance, at first sight, podría pensar, podría \
     pensarse, podrías pensar, podría parecer, a primera vista, pourrait \
     penser, pourrait croire, à première vue, könnte denken, könnte meinen, \
     könnte man denken, könnte man meinen, auf den ersten blick, poderia \
     pensar, poderia parecer, à primeira vista, potrebbe pensare, potrebbe \
     sembrare, a prima vista, incorrectly, mistakenly, wrongly, erroneously, \
     erróneamente, incorrectamente, equivocadamente, por error, à tort, par \
     erreur, incorrectement, fälschlicherweise, fälschlich, irrtümlich, \
     erroneamente, incorretamente, por engano, per errore",
);

/// What begins a remark about the answer, as in "The answer is clear from the
/// text".
pub(super) static VAGUE: List = List::new(
    "clear, obvious, simple, easy, trivial, straightforward, correct, right, \
     wrong, incorrect, exact, unique, given, shown, found, stated, hidden, \
     written, explained, supported, based, derived, determined, obtained, \
     below, above, here, there, unknown, uncertain, unclear, different, very, \
     quite, rather, fairly, pretty, relatively, also, already, always, not, \
     in, on, from, to, that, what, they, he, she, you, nobody, nothing, \
     everything, something, clara, claro, obvia, obvio, evidente, sencilla, \
     sencillo, fácil, correcta, correcto, incorrecta, exacta, única, abajo, \
     arriba, aquí, desconocida, muy, bastante, también, ya, siempre, claire, \
     évidente, facile, correcte, incorrecte, exacte, ici, inconnue, très, \
     assez, aussi, déjà, toujours, klar, offensichtlich, einfach, leicht, \
     eindeutig, richtig, falsch, korrekt, unten, oben, hier, unbekannt, sehr, \
     ziemlich, recht, auch, schon, immer, óbvia, óbvio, simples, correta, \
     correto, incorreta, exata, abaixo, acima, aqui, desconhecida, muito, \
     também, já, sempre, chiara, ovvia, ovvio, semplice, corretta, corretto, \
     errata, esatta, unica, sotto, sopra, qui, sconosciuta, molto, abbastanza, \
     anche, già",
);

/// Titles for a part of a reply. They are no answers.
pub(super) static TITLES: List = List::new(
    "step, steps, reasoning, analysis, explanation, calculation, calculations, \
     verification, summary, overview, thinking, approach, work, working, paso, \
     pasos, razonamiento, análisis, explicación, cálculo, cálculos, \
     verificación, resumen, étape, étapes, raisonnement, analyse, explication, \
     calcul, calculs, vérification, résumé, schritt, schritte, begründung, \
     erklärung, berechnung, rechnung, überprüfung, zusammenfassung, \
     überlegung, passo, passos, raciocínio, análise, explicação, verificação, \
     resumo, passaggio, passaggi, ragionamento, analisi, spiegazione, calcolo, \
     calcoli, verifica, riepilogo",
);

/// How a reply takes its leave after the answer.
pub(super) static PARTINGS: List = List::new(
    "hope this, hope that, hope it, i hope, let me know, feel free, good luck, \
     thank you, thanks, cheers, regards, enjoy, saludos, un saludo, \
     cordialement, viele grüße, abraços, saluti, confidence, source, sources, \
     espero, avísame, buena suerte, gracias, confianza, fuente, fuentes, \
     j'espère, n'hésitez, bonne chance, merci, confiance, ich hoffe, viel \
     erfolg, danke, konfidenz, quelle, quellen, boa sorte, obrigado, \
     confiança, fonte, fontes, spero, buona fortuna, grazie, fiducia, fonti",
);

/// What begins to correct an answer, as in "The answer is 42. Wait, 41." and
/// "Sorry, I forgot the driver. That makes 43."
pub(super) static DOUBTS: List = List::new(
    "wait, sorry, oops, hmm, hold on, on second thought, on reflection, on \
     second look, looking again, on rereading, upon rereading, rereading, \
     recount, recounting, correcting, edit, update, i forgot, my apologies, \
     apologies, espera un momento, espera, un momento, perdón, pensándolo \
     bien, al releer, releyendo, recontando, corrigiendo, olvidé, me \
     olvidé, se me olvidó, à la réflexion, en relisant, en recomptant, en \
     corrigeant, j'ai oublié, désolé, désolée, attends, attendez, un \
     moment, pardon, moment mal, moment, warte mal, warte, halt, stopp, \
     entschuldigung, tut mir leid, ich habe vergessen, beim erneuten lesen, \
     beim nochmaligen lesen, espere, um momento, desculpe, desculpa, \
     pensando bem, ao reler, relendo, corrigindo, esqueci, aspetta un \
     attimo, aspetta, un attimo, scusa, scusate, ripensandoci, rileggendo, \
     ricontando, correggendo, ho dimenticato, no wait, on closer \
     inspection, on closer look, i'm sorry, i am sorry, hang on, let me \
     correct, let me redo, i skipped, i missed, i overlooked, on second \
     thoughts, come to think of it, thinking again, upon reflection, \
     reconsidering, pensándolo mejor, bien pensado, ahora que lo pienso, \
     mirándolo mejor, en y repensant, réflexion faite, tout bien réfléchi, \
     bei näherer betrachtung, bei genauerem hinsehen, wenn ich es recht \
     bedenke, pensando melhor, olhando melhor, repensando, a pensarci bene, \
     pensandoci bene, pensandoci meglio, a ben pensare, a ben vedere, \
     riflettendoci, lo siento, disculpa, disculpe, disculpas, me salté, je \
     m'excuse, mes excuses, toutes mes excuses, j'ai sauté, es tut mir \
     leid, verzeihung, ich habe übersehen, sinto muito, pulei, mi dispiace, \
     chiedo scusa, ho saltato, recalculating, recalculated, redoing the \
     calculation, recalculando, rehaciendo el cálculo, en recalculant, en \
     refaisant le calcul, neu gerechnet, neu berechnet, nochmal gerechnet, \
     noch einmal gerechnet, nachgerechnet, refazendo a conta, refazendo o \
     cálculo, ricalcolando, rifacendo il calcolo",
);

/// What corrects an answer only when its own sentence has another one, as in
/// "Actually, 41."
pub(super) static TURNS: List = List::new(
    "actually, en realidad, mejor dicho, en fait, plutôt, eigentlich, na \
     verdade, aliás, in realtà, anzi, or rather, make that, i meant, let me \
     change that to, o mejor dicho, quise decir, ou plutôt, je voulais dire, \
     besser gesagt, vielmehr, ich meinte, ou melhor, quis dizer, o meglio, \
     volevo dire",
);

/// What can also begin an explanation, as in "Alternatively, start with Ben"
/// and "No, Ben was in the garden".
pub(super) static MAYBE: List = List::new(
    "alternatively, maybe, perhaps, quizás, tal vez, peut-être, vielleicht, \
     talvez, forse, no, non, nein, não, nope, i mean, quiero decir, digo, je \
     veux dire, ich meine, quero dizer, voglio dire, quer dizer",
);

/// Words of these lists that begin many other sentences, as "Update the total"
/// and "No other option fits". A sign has to follow them.
pub(super) static LABELS: List = List::new(
    "no, non, nein, não, edit, update, recount, espera, espere, moment, halt, \
     warte, aspetta, digo",
);

/// What takes an answer back by itself, as in "The answer is 42. I was wrong."
pub(super) static REGRETS: List = List::new(
    "correction, my mistake, my bad, i made a mistake, i made an error, i was \
     wrong, i was mistaken, i miscounted, i misread, i miscalculated, i \
     misspoke, i mixed up, i take that back, i take it back, i stand \
     corrected, scratch that, strike that, corrección, me equivoqué, me he \
     equivocado, me confundí, me he confundido, error mío, leí mal, he leído \
     mal, conté mal, he contado mal, me corrijo, rectifico, retiro lo dicho, \
     je me suis trompé, je me suis trompée, erreur de ma part, je me corrige, \
     je corrige, je rectifie, j'ai mal lu, j'ai mal compté, rectification, \
     korrektur, berichtigung, mein fehler, ich korrigiere, ich habe mich \
     geirrt, ich habe mich verzählt, ich habe mich verlesen, ich habe mich \
     verrechnet, ich habe mich vertan, ich nehme das zurück, correção, \
     retificação, corrijo-me, retifico, me enganei, enganei-me, errei, erro \
     meu, li mal, contei mal, correzione, rettifica, mi correggo, rettifico, \
     ho sbagliato, mi sono sbagliato, mi sono sbagliata, errore mio, ho letto \
     male, ho contato male, i change my answer, i'm changing my answer, i am \
     changing my answer, changing my answer, i'll change my answer, i will \
     change my answer, i changed my mind, cambio mi respuesta, cambio de \
     opinión, je change ma réponse, je change d'avis, ich ändere meine \
     antwort, mudo minha resposta, mudo a minha resposta, mudo de ideia, \
     cambio la mia risposta, cambio idea, disregard what, disregard my, \
     disregard the above, ignore what i, ignore my previous, ignore my \
     earlier, ignore the above, forget what i, corrijo, ignora lo anterior, \
     ignora lo que, olvida lo anterior, olvida lo que, je reviens sur, je \
     reviens donc sur, je retire ma réponse, je retire ce que, ignore ce que, \
     ignorez ce que, oublie ce que, oubliez ce que, ich revidiere, \
     desconsidere o que, ignore o que, correggo, ritiro la risposta, ritiro la \
     mia risposta, ritiro quanto, ignora quanto, ignora quello che, dimentica \
     quello che",
);

/// What can stand before such a word, as in "Oh wait, 41."
pub(super) static OPENERS: List = List::new(
    "but, and, oh, ah, well, okay, ok, so, however, pero, y, bueno, sin \
     embargo, mais, et, cependant, aber, und, ach, jedoch, mas, e, bem, porém, \
     ma, beh, tuttavia, i see, veo que, je vois que, ich sehe, vejo que, vedo \
     che",
);

/// The words around "wrong" and "right" in a sentence that only judges the
/// answer before it, as "But that is not right" does.
pub(super) static ABOUT: List = List::new(
    "but, however, so, oh, sorry, actually, this, that, it, which, my, the, \
     above, answer, is, s, isn, t, was, wasn, can, be, pero, sin, embargo, \
     esto, eso, lo, que, mi, respuesta, anterior, es, era, está, mais, \
     cependant, c, ce, cela, ça, qui, ma, réponse, n, est, était, aber, \
     jedoch, leider, das, dies, meine, antwort, ist, war, mas, porém, isso, \
     isto, o, minha, a, resposta, é, estava, però, tuttavia, questo, ciò, che, \
     la, mia, risposta, è, clearly, obviously, también, auch, anche, of, \
     these, them, options, fit, fits, de, las, estas, opciones, encaja, ces, \
     des, der, optionen, davon, passt, destas, opções, serve, delle, queste, \
     opzioni",
);

/// What calls an answer wrong, or right with a denial.
pub(super) static BAD: List = List::new(
    "wrong, incorrect, false, mistaken, incorrecto, incorrecta, falso, falsa, \
     mal, erróneo, errónea, equivocado, equivocada, faux, fausse, incorrecte, \
     falsch, inkorrekt, errado, errada, incorreto, incorreta, sbagliato, \
     sbagliata, scorretto, scorretta, errato, errata, incorrectos, \
     incorrectas, falsos, falsas, erróneos, erróneas, equivocados, \
     equivocadas, fausses, incorrectes, errados, erradas, incorretos, \
     incorretas, sbagliati, sbagliate, scorretti, scorrette, falsi, errati, \
     errate",
);

/// What says that there is no answer, as in "On second thought, it is unknown."
pub(super) static UNSURE: List = List::new(
    "unknown, uncertain, unclear, undetermined, desconocido, desconocida, \
     incierto, incierta, inconnu, inconnue, incertain, incertaine, unbekannt, \
     unklar, ungewiss, desconhecido, desconhecida, incerto, incerta, \
     sconosciuto, sconosciuta",
);

/// What says the same of the options, as in "Wait, none of these fits."
pub(super) static NONE: List = List::new("none, ninguna, aucune, keine, nenhuma, nessuna");

/// What calls it right, or wrong with a denial.
pub(super) static GOOD: List = List::new(
    "right, correct, true, correcto, correcta, cierto, bien, correcte, juste, \
     vrai, bon, richtig, korrekt, stimmt, correto, correta, certo, corretto, \
     corretta, giusto",
);

/// The same of an option, as in "C fits best" and "C is the right one".
pub(super) static FITS: List = List::new(
    "fits, fit, works, work, wins, suits, best, better, good, one, encaja, \
     vale, funciona, gana, buena, bueno, mejor, convient, marche, bonne, \
     meilleure, meilleur, passt, funktioniert, besser, beste, gut, serve, \
     encaixa, melhor, boa, bom, funziona, quella, quello, giusta, buona, \
     buono, migliore",
);

/// What makes the value of a sentence the answer, as in "The correct count is
/// 43".
pub(super) static AMENDS: List = List::new(
    "correct, right, actual, rather, choose, pick, select, say, guess, go, \
     correcto, correcta, elijo, escojo, prefiero, quedo, diría, correcte, bon, \
     bonne, juste, choisis, prends, dirais, richtige, richtig, korrekte, \
     korrekt, wähle, nehme, würde, correto, correta, certo, certa, escolho, \
     prefiro, fico, diria, corretto, corretta, giusto, giusta, scelgo, \
     preferisco, prendo, direi",
);

/// The same in "It should be 43". In "The total must be 180" it can explain the
/// answer.
pub(super) static MUST: List = List::new(
    "should, must, debe, debería, doit, devrait, muss, müsste, sollte, deve, \
     deveria, dovrebbe",
);

/// The same in "It is 43 instead", but not in "Use a list instead".
pub(super) static INSTEAD: List = List::new("instead, stattdessen");

/// What a sentence says of a claim and not of an answer, as in "C is true".
pub(super) static TRUTHS: List = List::new(
    "true, false, cierto, cierta, verdadero, verdadera, falso, falsa, vrai, \
     vraie, faux, fausse, wahr, verdadeiro, verdadeira, vero, vera",
);

/// What makes a question ask for the option that is not like the others, as in
/// "All of these are mammals except".
pub(super) static EXCEPT: List = List::new(
    "except, least, error, mistake, odd, excepto, salvo, menos, sauf, excepté, \
     moins, erreur, außer, fehler, exceto, erro, tranne, eccetto, meno, errore",
);

/// How a sentence begins to correct an answer, as in "On reflection it should
/// be 43".
pub(super) static SHOULD: List = List::new(
    "it should be, it should have been, it must be, it has to be, that should \
     be, this should be, debería ser, debería haber sido, debe ser, tiene que \
     ser, devrait être, aurait dû être, doit être, es sollte, es müsste, es \
     muss, deveria ser, deveria ter sido, deve ser, tem que ser, dovrebbe \
     essere, avrebbe dovuto essere, deve essere",
);

/// What makes it the end of a calculation, as in "So it is 43". It can be a
/// step on the way.
pub(super) static CONCLUDES: List = List::new(
    "so, thus, therefore, hence, así, tanto, entonces, luego, donc, ainsi, \
     alors, conséquent, also, daher, somit, folglich, demnach, deshalb, então, \
     portanto, assim, logo, quindi, dunque, perciò, pertanto, allora",
);

/// What gives a value in a sentence that has nothing else, as in "That makes
/// 43" and "In total, 43".
pub(super) static GIVES: List = List::new(
    "give, gives, get, got, make, makes, leaves, equals, remain, remains, \
     total, there, da, dan, hacen, obtenemos, obtengo, quedan, hay, había, \
     sale, salen, donne, fait, font, obtient, obtenons, obtiens, reste, \
     restent, y, ergibt, ergeben, macht, gibt, bleiben, insgesamt, dá, dão, \
     obtemos, há, havia, restam, fa, fanno, dà, ottengo, otteniamo, ci, \
     restano, totale",
);

/// The same in a sentence about code, as in "The function returns 43".
pub(super) static RUNS: List = List::new(
    "program, code, function, script, print, prints, printed, outputs, \
     returns, returned, programa, código, función, imprime, devuelve, retorna, \
     programme, fonction, affiche, renvoie, retourne, programm, funktion, \
     liefert, druckt, aus, função, devolve, programma, codice, funzione, \
     stampa, restituisce",
);

/// What makes "Let me check: 42 / 7 = 6" no other answer.
pub(super) static CHECKS: List = List::new(
    "check, checking, recheck, verify, verifying, confirm, comprobar, \
     compruebo, comprobemos, comprobación, verificar, verifico, verifiquemos, \
     vérifier, vérifie, vérifions, vérification, prüfe, prüfen, überprüfen, \
     probe, verifiquei, verificando, confiro, conferindo, verifichiamo, \
     controllo, controlliamo, verifica",
);

/// What calls the answer right in a sentence without any other word, besides
/// the words of `GOOD`.
pub(super) static SURE: List = List::new(
    "exactly, perfect, great, good, fine, done, confirmed, verified, matches, \
     holds, exacto, exactamente, perfecto, confirmado, coincide, exactement, \
     parfait, confirmé, genau, perfekt, passt, bestätigt, exato, exatamente, \
     perfeito, confere, esatto, esattamente, perfetto, confermato",
);

/// The words that can stand beside a name, as in "Ben has the key" and "it was
/// Ben".
pub(super) static HAVE: List = List::new(
    "is, are, was, were, has, have, had, can, could, must, should, would, did, \
     does, fits, and, or, es, son, era, fue, tiene, tenía, está, estaba, \
     puede, debe, y, o, est, sont, était, avait, peut, doit, et, ou, ist, \
     sind, war, hat, hatte, kann, muss, heißt, lautet, und, oder, é, são, foi, \
     tem, tinha, pode, deve, e, è, sono, ha, aveva, può",
);

/// Words that only a German sentence has.
pub(super) static GERMAN: List = List::new(
    "der, die, das, den, dem, ist, sind, nicht, und, ein, eine, einen, einem, \
     einer, zum, zur, im, vom, sich, auch, hat, hatte, wird, kann, muss, \
     reicht",
);

/// What begins a step on the way, as in "Then 2 hours, so it is 12:00".
pub(super) static STEPS: List = List::new(
    "first, firstly, second, third, then, next, after, step, primero, segundo, \
     tercero, luego, después, paso, d'abord, premièrement, deuxièmement, \
     ensuite, puis, après, étape, zuerst, erstens, zweitens, danach, \
     anschließend, schritt, primeiro, depois, passo, prima, primo, secondo, \
     poi, dopo, passaggio",
);

/// The other words of a sentence that has nothing but a value.
pub(super) static AROUND: List = List::new(
    "then, would, think, believe, it, that, this, which, these, is, are, was, \
     be, been, s, d, ll, re, the, an, my, our, total, sum, result, count, \
     number, value, answer, option, choice, letter, order, output, day, \
     solution, final, new, overall, exact, real, true, i, we, get, got, have, \
     had, has, make, makes, making, means, meaning, gives, takes, took, lasts, \
     leaves, contains, to, in, all, now, still, just, simply, only, again, \
     and, but, with, actually, really, us, there, give, equals, remain, \
     remains, que, por, lo, es, son, era, sea, ser, sería, eso, esto, ello, \
     el, la, los, las, mi, suma, resultado, cuenta, número, valor, respuesta, \
     opción, letra, orden, salida, día, solución, nueva, nuevo, exacto, \
     exacta, verdadero, verdadera, yo, me, con, da, dan, hacen, tenemos, \
     tengo, significa, tarda, dura, contiene, tiene, creo, de, en, ahora, y, \
     pero, realmente, nos, hay, había, quedan, obtenemos, obtengo, sale, \
     salen, c, ce, cela, ça, est, sont, était, être, soit, le, les, l, ma, \
     mon, somme, résultat, compte, nombre, valeur, réponse, lettre, ordre, \
     sortie, jour, finale, nouveau, nouvelle, exacte, vrai, vraie, je, j, on, \
     nous, il, ai, avons, obtiens, obtient, obtenons, fait, font, donne, \
     signifie, dure, contient, reste, restent, au, pense, crois, et, mais, \
     par, maintenant, bien, damit, dann, das, dies, ist, sind, war, wäre, \
     sein, die, der, den, meine, gesamtzahl, summe, ergebnis, zahl, anzahl, \
     wert, antwort, buchstabe, reihenfolge, ausgabe, tag, lösung, endgültige, \
     neue, genaue, genau, ich, wir, man, sagen, komme, kommen, auf, habe, \
     haben, ergibt, ergeben, macht, bedeutet, heißt, dauert, enthält, gibt, \
     bleiben, hat, glaube, denke, dass, und, aber, nun, jetzt, insgesamt, \
     lautet, beträgt, doch, nur, eigentlich, tatsächlich, isso, isto, é, são, \
     seria, o, a, os, as, minha, meu, soma, contagem, resposta, opção, ordem, \
     saída, dia, solução, nova, novo, exato, exata, verdadeiro, verdadeira, \
     eu, nós, temos, tenho, obtenho, obtemos, dá, dão, há, havia, restam, \
     leva, contém, tem, acho, creio, em, e, mas, agora, com, è, sono, essere, \
     sarebbe, questo, ciò, gli, mia, mio, totale, somma, risultato, conteggio, \
     numero, valore, risposta, opzione, lettera, ordine, giorno, soluzione, \
     nuova, esatto, esatta, vero, vera, io, noi, abbiamo, ho, ottengo, \
     otteniamo, fa, fanno, dà, ha, ci, ne, restano, credo, penso, che, di, \
     adesso, ora",
);

/// What begins a sentence with another answer, as in "42. Or 43."
pub(super) static OTHERS: List = List::new("or, o, ou, oder, oppure");

/// What joins one answer to the next, as in "(A) and (C)".
pub(super) static JOINS: List = List::new(
    "and, or, also, y, o, e, también, et, ou, aussi, und, oder, auch, também, \
     anche, &, +",
);

/// What ends the unit of a number, as in "42 km in total".
pub(super) static STOPS: List = List::new(
    "is, are, was, were, be, because, since, in, for, from, as, which, that, \
     who, if, when, so, but, and, or, not, at, to, by, of, es, son, era, \
     porque, ya, en, para, desde, como, que, quien, si, cuando, así, pero, y, \
     o, no, por, est, sont, était, parce, puisque, dans, pour, depuis, comme, \
     qui, quand, donc, mais, et, ou, ne, ist, sind, war, weil, da, für, aus, \
     als, wie, wenn, also, aber, und, oder, nicht, é, são, já, em, se, quando, \
     então, mas, e, não, è, sono, perché, poiché, per, come, che, quindi, ma, \
     non",
);

/// The verdicts that say yes.
pub(super) static YES: List =
    List::new("yes, true, sí, verdadero, oui, vrai, ja, wahr, sim, verdadeiro, sì, vero");

/// The verdicts that say no.
pub(super) static NO: List = List::new("no, false, falso, non, faux, nein, falsch, não");

/// What a question can ask to judge, as in "So the statement is false."
pub(super) static CLAIMS: List = List::new(
    "statement, claim, assertion, proposition, sentence, afirmación, \
     enunciado, frase, proposición, affirmation, énoncé, phrase, behauptung, \
     aussage, satz, afirmação, proposição, affermazione, enunciato, \
     proposizione",
);

/// What cannot stand between a name and its value. "Undefined at x = 5" does
/// not give x a value.
pub(super) static HOLES: List = List::new(
    "at, for, except, but, when, where, near, until, en, para, excepto, salvo, \
     menos, cuando, pour, sauf, quand, bei, für, außer, wenn, em, exceto, \
     quando, per, tranne",
);

/// Words that say nothing of their own in a sentence that repeats the question,
/// as in "It is the capital of France" and "Ana has 42 apples".
pub(super) static FILLERS: List = List::new(
    "the, a, an, this, that, these, those, it, he, she, they, we, there, \
     here, is, are, was, were, be, been, will, would, has, have, had, do, \
     does, did, s, d, ll, t, now, then, el, la, los, las, un, una, este, esta, \
     esto, eso, ese, esa, él, ella, ellos, ellas, hay, había, es, son, era, \
     eran, fue, fueron, será, serán, sería, ha, han, tiene, tienen, tenía, \
     está, están, estaba, se, lo, le, les, ahora, l, une, ce, cet, cette, \
     ces, c, il, elle, ils, elles, on, y, est, sont, était, étaient, fut, \
     sera, seront, serait, ont, avait, maintenant, der, die, das, den, dem, \
     ein, eine, einen, einem, einer, dieser, diese, dieses, er, sie, ist, \
     sind, war, waren, wird, werden, wurde, wurden, wäre, hat, haben, \
     hatte, gibt, jetzt, nun, o, os, as, um, uma, isto, isso, ele, ela, \
     eles, elas, é, são, foi, foram, serão, seria, tem, têm, tinha, há, \
     havia, estão, agora, i, gli, uno, questo, questa, ciò, lui, lei, loro, \
     è, sono, erano, fu, sarà, saranno, sarebbe, hanno, aveva, ci, sta, si, \
     ora, adesso, person, one, persona, personne, pessoa, exactly, \
     exactamente, exactement, genau, exatamente, esattamente, total, cost, \
     price, amount, result, sum, coste, costo, precio, importe, resultado, \
     suma, coût, prix, montant, résultat, somme, kosten, preis, betrag, \
     ergebnis, summe, custo, preço, valor, soma, prezzo, importo, \
     risultato, somma, totale, estará, estarán, estarão",
);

/// What stands between a name and what holds of it.
pub(super) static BE: List = List::new(
    "is, are, was, were, es, son, era, eran, fue, fueron, est, sont, était, \
     étaient, fut, ist, sind, war, waren, é, são, foi, foram, è, sono, \
     erano, fu, be, será, serán, está, están, estará, estarán, sera, \
     seront, serait, wird, werden, serão, estão, sarà, saranno",
);

/// Words with one meaning whose forms differ by more than their end. "It took
/// 85 minutes" answers "How long did it take?", and "The winner is Ana" answers
/// "Who won?".
pub(super) static VERBS: List = List::new(
    "arrive arrived arrival, become became, begin began begun start \
     started starts, bite bit bitten, blow blew blown, \
     break broke broken, bring brought, build built, buy bought, catch \
     caught, choose chose chosen, come came, dig dug, draw drew drawn, \
     drink drank drunk, drive drove driven, eat ate eaten, fall fell \
     fallen, feed fed, feel felt, fight fought, find found, fly flew \
     flown, forget forgot forgotten, freeze froze frozen, get got gotten, \
     give gave given, go went gone, grow grew grown, hang hung, hear \
     heard, hide hid hidden, hold held, keep kept, know knew known, lay \
     laid, lead led, leave left depart departs departed departure, lend lent, lose lost, make made, mean \
     meant, meet met, pay paid, ride rode ridden, ring rang rung, rise \
     rose risen, run ran, say said, see saw seen, sell sold, send sent, \
     shake shook shaken, shoot shot, sing sang sung, sink sank sunk, sit \
     sat, sleep slept, speak spoke spoken, spend spent, spin spun, stand \
     stood, steal stole stolen, stick stuck, strike struck, sweep swept, \
     swim swam swum, swing swung, take took taken, teach taught, tear \
     tore torn, tell told, think thought, throw threw thrown, understand \
     understood, wake woke woken, wear wore worn, win won winner, write \
     wrote written author, ganó ganado ganador ganadora, escribió escrito \
     autor autora, gagné gagnant gagnante vainqueur, écrit écrivit auteur \
     autrice, gewann gewonnen gewinner gewinnerin sieger siegerin, \
     schrieb geschrieben autor autorin, ganhou ganhador ganhadora \
     vencedor vencedora, venceu vencedor vencedora, escreveu escrito \
     autor autora, vinto vinse vincitore vincitrice, scritto scrisse \
     autore autrice",
);

/// Verbs before the amount that a question asks for, beside those of `BE`, as
/// in "The journey takes 85 minutes."
pub(super) static MEASURES: List = List::new(
    "takes, took, lasts, lasted, weighs, weighed, measures, measured, \
     costs, equals, needs, needed, covers, covered, contains, has, have, \
     had, tarda, tardó, dura, duró, pesa, mide, cuesta, vale, necesita, \
     recorre, contiene, tiene, equivale, dure, prend, pèse, mesure, \
     coûte, vaut, parcourt, contient, dauert, wiegt, misst, kostet, \
     beträgt, braucht, enthält, hat, demora, mede, custa, percorre, \
     precisa, contém, tem, impiega, misura, costa",
);

/// Nouns that name any amount, and what can stand beside them, as in "The total
/// distance is 3 km." after "How far is it?". "The original price" is another one.
pub(super) static SUMS: List = List::new(
    "total, sum, result, amount, value, number, distance, duration, time, \
     length, height, width, depth, weight, mass, speed, age, price, cost, \
     area, volume, temperature, trip, journey, travel, whole, entire, final, \
     new, overall, distancia, duración, tiempo, longitud, altura, \
     anchura, profundidad, peso, masa, velocidad, edad, precio, coste, \
     costo, superficie, área, volumen, temperatura, viaje, trayecto, suma, \
     resultado, importe, cantidad, valor, número, entero, entera, nuevo, \
     nueva, durée, temps, longueur, hauteur, largeur, profondeur, poids, \
     vitesse, âge, prix, coût, aire, température, voyage, trajet, somme, \
     résultat, montant, valeur, nombre, entier, entière, nouveau, nouvelle, \
     entfernung, strecke, dauer, zeit, länge, höhe, breite, tiefe, gewicht, \
     masse, geschwindigkeit, alter, preis, kosten, fläche, volumen, \
     temperatur, reise, fahrt, fahrzeit, summe, ergebnis, betrag, wert, \
     zahl, anzahl, gesamte, gesamten, ganze, ganzen, neue, neuer, distância, \
     duração, tempo, comprimento, largura, profundidade, velocidade, idade, \
     preço, custo, viagem, trajeto, soma, quantia, quantidade, inteiro, \
     inteira, novo, nova, distanza, durata, lunghezza, altezza, larghezza, \
     profondità, velocità, età, prezzo, viaggio, tragitto, somma, risultato, \
     importo, quantità, valore, numero, intero, intera, nuovo, nuova, \
     finale, totale, gesamt",
);

/// Nouns for the kind of an answer, which it seldom repeats, as in "What is the
/// color of the car?"
pub(super) static KINDS: List = List::new(
    "color, colour, name, number, day, date, time, hour, year, month, letter, \
     word, value, nombre, número, día, fecha, hora, año, mes, letra, palabra, \
     valor, couleur, nom, numéro, jour, heure, année, mois, lettre, mot, \
     valeur, farbe, zahl, nummer, tag, datum, uhrzeit, zeit, jahr, monat, \
     buchstabe, wort, wert, cor, nome, dia, data, ano, mês, palavra, colore, \
     numero, giorno, ora, anno, mese, lettera, parola, valore",
);

/// What a question about a rest has in place of a noun, as in "How many remain?"
pub(super) static REMAINS: List = List::new(
    "left, remain, remains, stay, them, quedan, queda, sobran, faltan, restan, \
     restent, reste, manquent, bleiben, bleibt, übrig, davon, fehlen, sobram, \
     restam, ficam, faltam, restano, rimangono, avanzano, mancano, ne",
);

/// The words of a question that its answer seldom has.
pub(super) static QUESTIONS: List = List::new(
    "how, what, which, who, whom, whose, when, where, why, many, much, \
     long, old, far, tall, high, big, large, heavy, deep, wide, fast, qué, \
     cuál, cuáles, cuánto, cuánta, cuántos, cuántas, quién, quiénes, \
     cuándo, dónde, cómo, quel, quelle, quels, quelles, combien, qui, \
     quand, où, comment, quoi, que, qu, wie, viel, viele, lange, wer, wen, \
     wem, was, wann, wo, welche, welcher, welches, welchen, welchem, alt, \
     weit, hoch, groß, schwer, quanto, quanta, quantos, quantas, qual, \
     quais, quem, quando, onde, como, quale, quali, chi, dove, che, cosa, \
     come, quanti, quante",
);
