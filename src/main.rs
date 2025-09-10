use std::ffi::CString;
use rand::{rng, seq::SliceRandom};
#[derive(Debug)]
struct Deck{
    cards: Vec<Card>
}

impl Deck{
    fn new() -> Self{
        let suits = ["Hearts", "Diamonds", "Clubs", "Spades"];
        let values = ["Ace", "2", "3", "4", "5", "6", "7", "8", "9", "10", "Jack", "Queen", "King"];
        let mut cards = vec![];

        for suite in suits{
            for value in values{
                let card = Card::new(suite.to_string(), value.to_string());
                cards.push(card)
            }
        }
        Deck { cards }
    }
    fn shuffle(&mut self){
        let mut rng = rng();
        self.cards.shuffle(&mut rng);
    }
    fn deal(&mut self, num_cards:usize) -> Vec<Card>{
        self.cards.split_off( self.cards.len() - num_cards)
    }
}

#[derive(Debug)]
struct Card{
    suite: String,
    value: String
}

impl Card{
    fn new(suite: String, value: String) -> Self {
        Card {suite, value}
    }
    fn print_card(&self){
        println!("{:#?} of {:#?}", self.value, self.suite)
    }
}

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();

    let cards = deck.deal(3); //needs error handling

    println!("Here's your hand: {:#?}", cards);
    println!("Here's the remaining deck: {:#?}", deck);

}

