use super::*;

#[test]
fn the_task_form_on_this_page_comes_back_here_with_its_project() {
    let view = task_form(TaskFormOptions::default(), "7", "/here/7");

    assert_eq!(view.action, "/tasks");
    assert_eq!(view.form.project_id, "7");
    assert_eq!(view.form.return_to, "/here/7");
}
