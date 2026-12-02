<!-- This guide is the project's to edit. It is read by whoever fills the `layout` hole of an
aggregate's detail page, or restyles the page written without one (a person, or a model asked to):
change it when your pages follow other habits, and the next fill follows them. -->

# Laying out an aggregate's detail page

The detail page (`adapters/pages/<root>_show.html`) is written once, and is yours from then on: a
later change to the root does not write it again. Below the root's values (the `<dl>`) come its
parts, in one of two ways:

- **No method form to place** (a read-only root, or no method ticked): the parts are written as a
  plain default, one askama macro per type the root holds, below the page's `{% endblock %}`.
  `show_<root>` shows the root's parts; each part's macro (`show_item`) shows its values in a
  `<dl>` and calls the macros of what it holds: a list as an `<al-stack>` of `<al-card>`s that
  says so when it is empty, an optional part when it is there, an enum as its variant's name.
  Restyle it by the rules below; the route tests still judge it.
- **Method forms to place**: the parts and the forms are one hole, `layout`, between the `<dl>`
  and the Delete button, because a form goes beside the part its method acts on, which the
  template cannot tell yet. The hole is askama HTML; everything else on the page, and every
  route, is written and judged by the route tests; you change none of it.

What you have in the template:

- the root, under its snake_case name (`workout`), read through its public fields:
  `workout.entries`, `entry.sets`, `set.reps`. A field holds what the struct holds:
  `Vec<Entry>` for a list, `Option<…>` for an optional part, a value for a plain field;
- `forms`, the macros of `components/<root>_forms.html`: one per method the use cases step
  wrote (`forms::add_entry`, `forms::log_set`). Each form posts to `/<plural>/<id>/<method>`, shows its own messages after a refusal,
  and comes back to this page.

## The rules

1. **Parts under their parent, in the model's order.** A list (`Vec<Entry>`) is a list on the
   page, in the order the aggregate holds it; a part's own parts sit inside it (an entry's sets
   in a table inside that entry). Never sort or filter: the order is the aggregate's. The root's
   own values are already shown above the hole: do not repeat them.
2. **Each method's form beside what it acts on.** A macro's arguments are the ids of the parts
   with an id of their own that the method takes (`entry: EntryId`) and the places in a list it
   takes (`position: usize`), in the method's order; they are the form's hidden fields. Everything
   else (a number, a text, a reference to another root) is a field the person fills in, and a
   reference to another root is a `<select>` of its rows already.
   - A method that takes a part's id (`log_set(entry, …)`) is called once per such part,
     inside it, with its id: `{% call forms::log_set(entry.id) %}{% endcall %}`.
   - A method that takes no part's id (`add_entry(exercise)`) is called once, after the list
     it adds to: `{% call forms::add_entry() %}{% endcall %}`.
   - A part with no id of its own (a `Set`) is reached by its parent's id and its place, counted
     from 0: `remove_set(entry, position)` is called once per set, beside it, with
     `{% call forms::remove_set(entry.id, loop.index0) %}{% endcall %}`.

   Call every macro the forms file has; the route tests look for each form's `action`. A
   read-only root has no forms file: lay out its parts and call nothing.
3. **The app's components.** Lay things out with the `al-` elements the other pages use:
   `<al-stack gap="sm">` for a column, `<al-card>` for a part that stands alone (its heading an
   `<h2 slot="header">`, an `<h3>` one level further in), `<al-table>` around a `<table>` of plain
   values.
4. **Values as their fields give them.** A plain value shows as `{{ set.reps }}`; an optional
   one as `{% if let Some(value) = entry.note %}{{ value }}{% endif %}`; a value of your own
   type through its own fields (`{{ set.weight.value }} {{ set.weight.unit }}`). A
   reference to another root shows as its id (`{{ entry.exercise }}`): the page has no other
   root's rows to name it by.
5. **No htmx.** No `hx-` attribute in the hole: the forms are plain posts and the page is a plain
   page. The Delete button below the hole is the page's only htmx.
6. **An empty list says so**, at every level: `{% if workout.entries.is_empty() %}<p>No
   entries yet.</p>{% endif %}`, and the same for an entry with no sets.

## Example

`Workout` owns `entries: Vec<Entry>`; an `Entry` has `exercise: ExerciseId` and
`sets: Vec<Set>`; a `Set` has `reps: u32` and `weight: f64`. Its methods are
`add_entry(exercise)` and `log_set(entry, reps, weight)`. The hole is:

```html
<al-stack gap="md">
  {% if workout.entries.is_empty() %}
  <p>No entries yet.</p>
  {% endif %}
  {% for entry in workout.entries %}
  <al-card>
    <h2 slot="header">{{ entry.exercise }}</h2>
    {% if entry.sets.is_empty() %}
    <p>No sets yet.</p>
    {% endif %}
    <al-table>
      <table>
        <thead><tr><th>Reps</th><th>Weight</th></tr></thead>
        <tbody>
          {% for set in entry.sets %}
          <tr><td>{{ set.reps }}</td><td>{{ set.weight }}</td></tr>
          {% endfor %}
        </tbody>
      </table>
    </al-table>
    {% call forms::log_set(entry.id) %}{% endcall %}
  </al-card>
  {% endfor %}
  {% call forms::add_entry() %}{% endcall %}
</al-stack>
```

`log_set` sits inside each entry, given that entry's id (its hidden `entry` field); `add_entry`
sits once, under the list. A part with no id of its own (a `Set`) has no hidden field: a method
that acts on one by its place (`position: usize`) asks for that place as a number in its form.
