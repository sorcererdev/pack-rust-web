<!-- This guide is the project's to edit. It is read by whoever restyles an aggregate's detail
page (a person, or a model asked to): change it when your pages follow other habits, and the next
restyle follows them. -->

# Laying out an aggregate's detail page

The detail page (`adapters/pages/<root>_show.html`) is written once, and is yours from then on: a
later change to the root does not write it again. It has no hole. Below the root's values (the
`<dl>`) come its parts and its method forms, written as a plain default:

- **One askama macro per type the root holds**, below the page's `{% endblock %}`.
  `show_<root>` shows the root's parts; each part's macro (`show_entry`) shows its values in a
  `<dl>` and calls the macros of what it holds: a list as an `<al-stack>` of `<al-card>`s that says
  so when it is empty, an optional part when it is there, an enum as its variant's name.
- **A macro's arguments** are the parts with an id of their own that hold its type, outermost
  first, then the type itself: `show_set(entry, set)`. So a form inside it can give every id its
  method takes. (The model says which: each type's `id_path`.)
- **Each method's form sits beside what it acts on**, placed by what the model says of the
  method's parameters (below). A form posts to `/<plural>/<id>/<method>`, shows its own messages
  after a refusal and comes back to this page.

## Where each form goes

The model gives each method three facts, read from its parameters: `acts_on`, the part whose id it
takes (the deepest, when it takes several: `remove_set(entry: EntryId, set: SetId)` acts on `Set`);
`counts`, the list its place counts in when it takes one (`move_up(entry: usize)` counts in
`entries`); and `one_path`, whether its ids and its place all lead down to that one part. The page
places each form by them:

| the method takes | its form goes | it is called with |
|---|---|---|
| no part's id and no place (`add_entry(exercise)`) | once, below the parts | nothing: `forms::add_entry()` |
| a part's id (`log_set(entry, reps, weight)`) | at the end of that part's macro, so inside each entry | the id: `forms::log_set(entry.id)` |
| ids of a part and of the parts holding it (`remove_set(entry, set)`) | at the end of the deepest part's macro, beside each set | each id: `forms::remove_set(entry.id, set.id)` |
| a place in a list (`move_up(entry: usize)`, `remove_step(item, step: usize)`) | beside each item of the list it counts in | the ids, then the place: `forms::move_up(loop.index0)` |
| ids or places that lead to no one part (`swap_entries(first: usize, second: usize)`, two ids of one part, a place whose name names none of the part's lists such as `move_entry(entry, to: usize)`, a part inside an enum's variant) | once, below the parts | nothing: its ids and places are fields the person fills in |

Each form's macro (in `components/<root>_forms.html`) takes, as hidden fields, exactly the ids and
the place it is called with here; everything else (a number, a text, a reference to another root,
a `<select>` of its rows) is a field the person fills in. A place is counted from 0, and it is the
place when the page was drawn: if the list changes before the form is sent (in another tab), the
same number names another item.

The rules are the template's (`templates/show.html.dt` and `forms.html.dt` beside this guide), not
spellbook's: change them there and every page written after follows.

## Restyling the page

Restyle freely; the route tests judge each form by its `action`, so keep every form called once
somewhere it shows over the full sample.

1. **Parts under their parent, in the model's order.** A list (`Vec<Entry>`) is a list on the
   page, in the order the aggregate holds it; a part's own parts sit inside it (an entry's sets
   in a table inside that entry). Never sort or filter: the order is the aggregate's, and a form
   that takes a place counts in that order. The root's own values are already shown above: do
   not repeat them.
2. **Each method's form beside what it acts on**, called with the arguments the table above
   gives. Call every macro the forms file has. A read-only root has no forms file: lay out its
   parts and call nothing.
3. **The app's components.** Lay things out with the `al-` elements the other pages use:
   `<al-stack gap="sm">` for a column, `<al-card>` for a part that stands alone (its heading an
   `<h2 slot="header">`, an `<h3>` one level further in), `<al-table>` around a `<table>` of plain
   values.
4. **Values as their fields give them.** A plain value shows as `{{ set.reps }}`; an optional
   one as `{% if let Some(value) = entry.note %}{{ value }}{% endif %}`; a value of your own
   type through its own fields (`{{ set.weight.value }} {{ set.weight.unit }}`). A
   reference to another root shows as its id (`{{ entry.exercise }}`): the page has no other
   root's rows to name it by.
5. **No htmx.** No `hx-` attribute among the parts: the forms are plain posts and the page is a
   plain page. The Delete button at the bottom is the page's only htmx.
6. **An empty list says so**, at every level: `{% if workout.entries.is_empty() %}<p>No
   entries yet.</p>{% endif %}`, and the same for an entry with no sets.

## Example

`Workout` owns `entries: Vec<Entry>`; an `Entry` has `id: EntryId`, `exercise: ExerciseId` and
`sets: Vec<Set>`; a `Set` has `id: SetId`, `reps: i64` and `weight: f64`. Its methods are
`add_entry(exercise)`, `log_set(entry, reps, weight)`, `remove_set(entry, set)` and
`move_up(entry: usize)`. The written page holds, below the root's values:

```html
{% call show_workout(workout) %}{% endcall %}
{% call forms::add_entry() %}{% endcall %}
```

and, below the page's block, among the macros:

```html
{% macro show_workout(workout) %}
  … {% for entry in workout.entries %}
      <al-card>
        {% call show_entry(entry) %}{% endcall %}
        {% call forms::move_up(loop.index0) %}{% endcall %}
      </al-card>
    {% endfor %} …
{% endmacro %}

{% macro show_entry(entry) %}
  … {% for set in entry.sets %}<al-card>{% call show_set(entry, set) %}{% endcall %}</al-card>{% endfor %} …
  {% call forms::log_set(entry.id) %}{% endcall %}
{% endmacro %}

{% macro show_set(entry, set) %}
  <dl><dt>Reps</dt><dd>{{ set.reps }}</dd><dt>Weight</dt><dd>{{ set.weight }}</dd></dl>
  {% call forms::remove_set(entry.id, set.id) %}{% endcall %}
{% endmacro %}
```
