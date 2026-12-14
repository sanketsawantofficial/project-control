// What the phone keeps between starts, as its parts read and write it: the app keeps it in
// its private storage, the tests in memory.
package dev.projectcontrol.deck.phone

interface PhoneKeep {
    var tallyScene: String?
    var jobScreen: String?
    var deskSign: String?
    var language: String
    var countdown: Int
    var keySize: String
    var textSize: Int
    var panicLeft: Boolean
    var pageLayouts: String?
    var signFollows: Boolean
    var welcomed: Boolean
    var tourDone: Boolean
    var planSent: Boolean
    var plan: String?
    var reminder: Int
    var effects: String
    var options: String?
    var phoneLabel: String?
}
