# Controller MIDI

## Project Description

This is a cross-platform tool which should work on Windows, MacOs, and Linux. It is coded in Rust and uses the WxDragon library for its UI. It must be accessible to screen readers. Its purpose is to output MIDI that can be routed through a virtual midi cable into a DAW such as Reaper. For inspiration, look at the project found at:  "C:\programming\rust\contest"

The way notes are triggerd on the synthesizer page of that project should be the same way they are triggered in this project. The only difference being that this project sends out MIDI messages rather than synthesizing audio.

## Implementation of MIDI

The right stick should send note information in a similar way as the Con-test project does. When the stick is moved around in a circle, it should send a note off message before triggering the note on message for the next note to be played.  In other words, this is monophonic. For now, we'll send each note with velocity 64 and release velocity 64. The left stick should trigger pitch bend on the Y axis, and act as a modulation wheel (MIDI CC1) on the X axis but should be configurable as laid out in the UI section. The triggers should act independently of one another, and send (left trigger = CC64, right trigger = CC11). The triggers willa also be configurable as laid out in the UI section.

## Controllers

This project should work with any controller that supports XInput. It should work over USB as well as bluetooth.

## UI

* Control for setting the octave directly
* Control for setting the scale / mode of notes (Include same options as found in Con-test)
* Control to swap the function of the left and right stick e.g. right stick notes, left stick modulation or right stick modulation, left stick notes
* Control to select which MIDI channel the tool outputs on (including all channels)
* Controls to select which MIDI CC the X and Y axis of the modulation stick will trigger, providing numbers as well as friendly names where known
* Controls to select which MIDI CC the triggers will send.